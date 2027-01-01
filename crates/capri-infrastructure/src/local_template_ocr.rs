//! Local, model-free template OCR for explicit window-frame regions.
//!
//! The dependency is built with default features disabled: no SIMD intrinsics,
//! CUDA, OpenCL, ONNX import, web server, or network client. System fonts are
//! read from fixed OS font locations; frame pixels are never written to disk.

use capri_application::computer_use::LocalOcrPort;
use capri_domain::computer_use::{
    CapturedWindowFrame, FrameRegion, ObservationFailure, OcrCharacterSnapshot, OcrLineSnapshot,
};
use crate::local_template_engine::{GrayImage, TemplateOcr};
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::sync::OnceLock;

const MAX_FRAME_PIXELS: u64 = 16_000_000;
const MAX_FRAME_BYTES: usize = 64 * 1024 * 1024;
const MAX_REGION_DIMENSION: u32 = 4_096;
const MAX_REGION_PIXELS: u64 = 2_000_000;
const MAX_OCR_LINES: usize = 128;
const MAX_OCR_CHARACTERS: usize = 4_096;

/// CPU-only template OCR. The template library is initialized lazily on the
/// first request, inside a private Rayon pool capped at two threads.
pub struct LocalTemplateOcrAdapter {
    pool: ThreadPool,
    engine: OnceLock<Result<TemplateOcr, String>>,
}

impl LocalTemplateOcrAdapter {
    pub fn new(max_threads: usize) -> Result<Self, ObservationFailure> {
        let pool = ThreadPoolBuilder::new()
            .num_threads(max_threads.clamp(1, 2))
            .thread_name(|index| format!("capri-local-ocr-{index}"))
            .build()
            .map_err(|_| ObservationFailure::Unavailable)?;

        Ok(Self {
            pool,
            engine: OnceLock::new(),
        })
    }

    #[cfg(test)]
    fn with_engine_for_tests(engine: TemplateOcr) -> Result<Self, ObservationFailure> {
        let adapter = Self::new(1)?;
        let _ = adapter.engine.set(Ok(engine));
        Ok(adapter)
    }
}

impl LocalOcrPort for LocalTemplateOcrAdapter {
    fn recognize_region(
        &self,
        frame: &CapturedWindowFrame,
        region: FrameRegion,
    ) -> Result<Vec<OcrLineSnapshot>, ObservationFailure> {
        let gray = crop_to_grayscale(frame, region)?;
        let result = self.pool.install(|| {
            let engine = self
                .engine
                .get_or_init(TemplateOcr::new)
                .as_ref()
                .map_err(|_| ObservationFailure::Unavailable)?;
            Ok::<_, ObservationFailure>(engine.recognize(&gray))
        })?;

        if result.lines.len() > MAX_OCR_LINES {
            return Err(ObservationFailure::ResourceLimit);
        }

        let mut lines = Vec::with_capacity(result.lines.len());
        let mut total_characters = 0usize;

        for line in result.lines {
            if line.chars.is_empty() || line.text.chars().count() > MAX_OCR_CHARACTERS {
                return Err(ObservationFailure::ProviderFailure);
            }

            total_characters = total_characters
                .checked_add(line.chars.len())
                .ok_or(ObservationFailure::ResourceLimit)?;
            if total_characters > MAX_OCR_CHARACTERS {
                return Err(ObservationFailure::ResourceLimit);
            }

            let bounds = offset_box(region, line.x0, line.y0, line.x1, line.y1)?;
            let mut characters = Vec::with_capacity(line.chars.len());
            let mut score_sum = 0.0f32;

            for character in line.chars {
                let bounds = offset_box(
                    region,
                    character.x0,
                    character.y0,
                    character.x1,
                    character.y1,
                )?;
                if !character.score.is_finite() || !(0.0..=1.0).contains(&character.score) {
                    return Err(ObservationFailure::ProviderFailure);
                }

                score_sum += character.score;
                characters.push(OcrCharacterSnapshot {
                    character: character.char,
                    bounds,
                    match_score: character.score,
                });
            }

            let match_score = score_sum / characters.len() as f32;
            if !match_score.is_finite() || !(0.0..=1.0).contains(&match_score) {
                return Err(ObservationFailure::ProviderFailure);
            }

            lines.push(OcrLineSnapshot {
                text: line.text,
                bounds,
                match_score,
                characters,
            });
        }

        Ok(lines)
    }
}

fn crop_to_grayscale(
    frame: &CapturedWindowFrame,
    region: FrameRegion,
) -> Result<GrayImage, ObservationFailure> {
    if frame.width == 0 || frame.height == 0 {
        return Err(ObservationFailure::ResourceLimit);
    }

    let frame_pixels = u64::from(frame.width)
        .checked_mul(u64::from(frame.height))
        .ok_or(ObservationFailure::ResourceLimit)?;
    if frame_pixels > MAX_FRAME_PIXELS {
        return Err(ObservationFailure::ResourceLimit);
    }
    let expected_frame_bytes = usize::try_from(frame_pixels)
        .ok()
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or(ObservationFailure::ResourceLimit)?;
    if expected_frame_bytes > MAX_FRAME_BYTES || frame.rgba8.len() != expected_frame_bytes {
        return Err(ObservationFailure::ResourceLimit);
    }

    if region.width == 0
        || region.height == 0
        || region.width > MAX_REGION_DIMENSION
        || region.height > MAX_REGION_DIMENSION
        || u64::from(region.width) * u64::from(region.height) > MAX_REGION_PIXELS
    {
        return Err(ObservationFailure::ResourceLimit);
    }

    let right = region
        .x
        .checked_add(region.width)
        .ok_or(ObservationFailure::InvalidRequest)?;
    let bottom = region
        .y
        .checked_add(region.height)
        .ok_or(ObservationFailure::InvalidRequest)?;
    if right > frame.width || bottom > frame.height {
        return Err(ObservationFailure::InvalidRequest);
    }

    let output_len = usize::try_from(region.width)
        .ok()
        .and_then(|width| {
            usize::try_from(region.height)
                .ok()
                .and_then(|height| width.checked_mul(height))
        })
        .ok_or(ObservationFailure::ResourceLimit)?;
    let mut gray = Vec::with_capacity(output_len);

    for y in region.y..bottom {
        for x in region.x..right {
            let pixel_index = usize::try_from(
                u64::from(y)
                    .checked_mul(u64::from(frame.width))
                    .and_then(|row| row.checked_add(u64::from(x)))
                    .and_then(|pixel| pixel.checked_mul(4))
                    .ok_or(ObservationFailure::ResourceLimit)?,
            )
            .map_err(|_| ObservationFailure::ResourceLimit)?;

            let red = u32::from(frame.rgba8[pixel_index]);
            let green = u32::from(frame.rgba8[pixel_index + 1]);
            let blue = u32::from(frame.rgba8[pixel_index + 2]);
            // Rec. 709 luma approximation. Alpha is intentionally ignored:
            // the WGC contract does not currently promise its interpretation.
            let luma = (2_126 * red + 7_152 * green + 722 * blue + 5_000) / 10_000;
            gray.push(luma.min(255) as u8);
        }
    }

    Ok(GrayImage {
        width: region.width as usize,
        height: region.height as usize,
        data: gray,
    })
}

fn offset_box(
    region: FrameRegion,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> Result<FrameRegion, ObservationFailure> {
    if x1 <= x0 || y1 <= y0 {
        return Err(ObservationFailure::ProviderFailure);
    }
    let x = u32::try_from(x0).map_err(|_| ObservationFailure::ResourceLimit)?;
    let y = u32::try_from(y0).map_err(|_| ObservationFailure::ResourceLimit)?;
    let width = u32::try_from(x1 - x0).map_err(|_| ObservationFailure::ResourceLimit)?;
    let height = u32::try_from(y1 - y0).map_err(|_| ObservationFailure::ResourceLimit)?;
    let mapped = FrameRegion::new(
        region
            .x
            .checked_add(x)
            .ok_or(ObservationFailure::ResourceLimit)?,
        region
            .y
            .checked_add(y)
            .ok_or(ObservationFailure::ResourceLimit)?,
        width,
        height,
    );

    let right = mapped
        .x
        .checked_add(mapped.width)
        .ok_or(ObservationFailure::ProviderFailure)?;
    let bottom = mapped
        .y
        .checked_add(mapped.height)
        .ok_or(ObservationFailure::ProviderFailure)?;
    if mapped.x < region.x
        || mapped.y < region.y
        || right > region.x + region.width
        || bottom > region.y + region.height
    {
        return Err(ObservationFailure::ProviderFailure);
    }

    Ok(mapped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local_template_engine::templates::{RenderedGlyph, TemplateRenderer};

    struct PixelFont;

    fn glyph_bits(character: char) -> Option<[&'static str; 7]> {
        Some(match character {
            'H' => [
                "10001", "10001", "10001", "11111", "10001", "10001", "10001",
            ],
            'i' => [
                "00100", "00000", "00100", "00100", "00100", "00100", "00100",
            ],
            _ => return None,
        })
    }

    impl TemplateRenderer for PixelFont {
        fn face_count(&self) -> usize {
            1
        }

        fn render_char(&self, _face: usize, character: char, _px: u32) -> Option<RenderedGlyph> {
            let rows = glyph_bits(character)?;
            let cell = 3usize;
            let padding = 4usize;
            let width = 5 * cell + 2 * padding;
            let height = 7 * cell + 2 * padding + 1;
            let mut data = vec![255u8; width * height];

            for (row_index, row) in rows.iter().enumerate() {
                for (column, pixel) in row.chars().enumerate() {
                    if pixel == '1' {
                        for y in 0..cell {
                            for x in 0..cell {
                                data[(padding + row_index * cell + y) * width
                                    + padding
                                    + column * cell
                                    + x] = 0;
                            }
                        }
                    }
                }
            }

            Some(RenderedGlyph {
                width,
                height,
                data,
                baseline: (padding + 7 * cell) as f32,
            })
        }
    }

    #[test]
    fn crop_is_limited_to_the_requested_region_and_boxes_are_offset() {
        const FRAME_WIDTH: u32 = 80;
        const FRAME_HEIGHT: u32 = 40;
        const REGION: FrameRegion = FrameRegion::new(7, 5, 50, 30);

        let engine = TemplateOcr::with_renderer(&PixelFont).unwrap();
        let adapter = LocalTemplateOcrAdapter::with_engine_for_tests(engine).unwrap();
        let mut rgba8 = vec![255u8; (FRAME_WIDTH * FRAME_HEIGHT * 4) as usize];

        let glyphs = [
            (PixelFont.render_char(0, 'H', 10).unwrap(), 0usize),
            (PixelFont.render_char(0, 'i', 10).unwrap(), 20usize),
        ];
        for (glyph, offset_x) in glyphs {
            for y in 0..glyph.height {
                for x in 0..glyph.width {
                    let frame_x = REGION.x as usize + offset_x + x;
                    let frame_y = REGION.y as usize + y;
                    let index = (frame_y * FRAME_WIDTH as usize + frame_x) * 4;
                    let value = glyph.data[y * glyph.width + x];
                    rgba8[index] = value;
                    rgba8[index + 1] = value;
                    rgba8[index + 2] = value;
                    rgba8[index + 3] = 255;
                }
            }
        }

        let frame = CapturedWindowFrame {
            width: FRAME_WIDTH,
            height: FRAME_HEIGHT,
            rgba8,
        };
        let lines = adapter.recognize_region(&frame, REGION).unwrap();
        let text: String = lines.iter().map(|line| line.text.as_str()).collect();
        assert!(
            text.contains('H') && text.contains('i'),
            "recognized: {text:?}"
        );
        assert!(lines.iter().all(|line| line.bounds.x >= REGION.x));
        assert!(lines.iter().all(|line| line.bounds.y >= REGION.y));
        assert!(
            lines
                .iter()
                .flat_map(|line| &line.characters)
                .all(|character| {
                    character.bounds.x >= REGION.x && character.bounds.y >= REGION.y
                })
        );
    }

    #[test]
    fn out_of_frame_region_is_rejected_before_ocr() {
        let frame = CapturedWindowFrame {
            width: 1,
            height: 1,
            rgba8: vec![255, 255, 255, 255],
        };
        assert!(matches!(
            crop_to_grayscale(&frame, FrameRegion::new(1, 0, 1, 1)),
            Err(ObservationFailure::InvalidRequest)
        ));
    }
}
