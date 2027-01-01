//! Capri's self-contained CPU template OCR prototype.
//!
//! This implementation is intentionally narrow: fixed local system-font
//! candidates, Latin/Portuguese glyphs, grayscale input, no model files,
//! no downloader, no image persistence, and no network dependencies.
//! It uses the Swash font rasterizer already present in the GPUI dependency
//! graph. The OCR segmentation and matching code is maintained in Capri.

use std::sync::Mutex;

use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source},
    zeno::Format,
};

const MAX_IMAGE_PIXELS: usize = 2_000_000;
const GRID_WIDTH: usize = 18;
const GRID_HEIGHT: usize = 24;
const MAX_LINE_GAP: usize = 3;
const FONT_SIZES: &[u32] = &[14, 18, 22, 26, 30];
const FONT_PATHS: &[&str] = &[
    "C:/Windows/Fonts/arial.ttf",
    "C:/Windows/Fonts/segoeui.ttf",
    "C:/Windows/Fonts/tahoma.ttf",
    "C:/Windows/Fonts/verdana.ttf",
    "C:/Windows/Fonts/times.ttf",
    "C:/Windows/Fonts/cour.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
];
const LATIN_CHARSET: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyzÀÁÂÃÇÉÊÍÓÔÕÚÜàáâãçéêíóôõúü.,:;!?()[]{}+-_/\\%#@&'\"=<>€";
const FONT_SOURCES: &[Source] = &[Source::Outline];

#[derive(Debug, Clone)]
pub struct GrayImage {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CharacterResult {
    pub char: char,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
    pub score: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LineResult {
    pub text: String,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
    pub chars: Vec<CharacterResult>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TemplateOcrResult {
    pub lines: Vec<LineResult>,
}

pub mod templates {
    #[derive(Debug, Clone)]
    pub struct RenderedGlyph {
        pub width: usize,
        pub height: usize,
        /// Grayscale glyph: black ink (0), white background (255).
        pub data: Vec<u8>,
        pub baseline: f32,
    }

    pub trait TemplateRenderer: Send + Sync {
        fn face_count(&self) -> usize;
        fn render_char(&self, face: usize, character: char, pixels: u32)
            -> Option<RenderedGlyph>;
    }
}

#[derive(Debug, Clone)]
struct GlyphTemplate {
    character: char,
    normalized: Vec<f32>,
    norm: f32,
}

pub struct TemplateOcr {
    templates: Vec<GlyphTemplate>,
}

impl std::fmt::Debug for TemplateOcr {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TemplateOcr")
            .field("template_count", &self.templates.len())
            .finish()
    }
}

impl TemplateOcr {
    /// Load only fixed OS font paths. No font is downloaded or written.
    pub fn new() -> Result<Self, String> {
        let renderer = SystemFontRenderer::load()?;
        Self::with_renderer(&renderer)
    }

    /// Builds a template bank from an injected renderer. The injection point
    /// allows deterministic synthetic-font tests without depending on host fonts.
    pub fn with_renderer(renderer: &dyn templates::TemplateRenderer) -> Result<Self, String> {
        if renderer.face_count() == 0 {
            return Err("No supported local font face was found".to_owned());
        }

        let mut templates = Vec::new();
        for face in 0..renderer.face_count() {
            for &pixels in FONT_SIZES {
                for character in LATIN_CHARSET.chars() {
                    let Some(glyph) = renderer.render_char(face, character, pixels) else {
                        continue;
                    };
                    let Some(normalized) = normalize_glyph(
                        &glyph.data,
                        glyph.width,
                        glyph.height,
                    ) else {
                        continue;
                    };
                    let norm = vector_norm(&normalized);
                    if norm > f32::EPSILON {
                        templates.push(GlyphTemplate {
                            character,
                            normalized,
                            norm,
                        });
                    }
                }
            }
        }

        if templates.is_empty() {
            return Err("Local font faces produced an empty OCR template bank".to_owned());
        }
        Ok(Self { templates })
    }

    /// Recognizes text in an already-cropped grayscale image.
    /// Invalid or empty buffers return no lines; callers enforce frame/crop bounds.
    pub fn recognize(&self, gray: &GrayImage) -> TemplateOcrResult {
        if gray.width == 0
            || gray.height == 0
            || gray.width.checked_mul(gray.height) != Some(gray.data.len())
            || gray.data.len() > MAX_IMAGE_PIXELS
        {
            return TemplateOcrResult::default();
        }

        let Some(mask) = binarize(&gray.data, gray.width, gray.height) else {
            return TemplateOcrResult::default();
        };
        let bands = line_bands(&mask, gray.width, gray.height);
        let mut lines = Vec::new();

        for (line_y0, line_y1) in bands {
            let runs = column_runs(&mask, gray.width, line_y0, line_y1);
            if runs.is_empty() {
                continue;
            }

            let mut widths: Vec<usize> = runs.iter().map(|(x0, x1)| x1 - x0).collect();
            widths.sort_unstable();
            let median_width = widths[widths.len() / 2].max(1);
            let word_gap = (median_width / 2).max(4);

            let mut text = String::new();
            let mut characters = Vec::with_capacity(runs.len());
            let mut previous_right = None;
            let mut line_x0 = usize::MAX;
            let mut line_x1 = 0usize;
            let mut actual_y0 = usize::MAX;
            let mut actual_y1 = 0usize;

            for (x0, x1) in runs {
                let Some((y0, y1)) = glyph_vertical_bounds(
                    &mask,
                    gray.width,
                    x0,
                    x1,
                    line_y0,
                    line_y1,
                ) else {
                    continue;
                };
                let glyph_width = x1 - x0;
                let glyph_height = y1 - y0;
                if glyph_width == 0 || glyph_height == 0 {
                    continue;
                }

                if previous_right.is_some_and(|right| x0.saturating_sub(right) > word_gap) {
                    text.push(' ');
                }

                let crop = extract_glyph(&mask, gray.width, x0, y0, x1, y1);
                let (character, score) = self.match_glyph(&crop, glyph_width, glyph_height);
                text.push(character);
                characters.push(CharacterResult {
                    char: character,
                    x0,
                    y0,
                    x1,
                    y1,
                    score,
                });

                line_x0 = line_x0.min(x0);
                line_x1 = line_x1.max(x1);
                actual_y0 = actual_y0.min(y0);
                actual_y1 = actual_y1.max(y1);
                previous_right = Some(x1);
            }

            if !characters.is_empty() {
                lines.push(LineResult {
                    text,
                    x0: line_x0,
                    y0: actual_y0,
                    x1: line_x1,
                    y1: actual_y1,
                    chars: characters,
                });
            }
        }

        TemplateOcrResult { lines }
    }

    fn match_glyph(&self, pixels: &[u8], width: usize, height: usize) -> (char, f32) {
        let Some(sample) = normalize_glyph(pixels, width, height) else {
            return ('?', 0.0);
        };
        let sample_norm = vector_norm(&sample);
        if sample_norm <= f32::EPSILON {
            return ('?', 0.0);
        }

        let mut best_character = '?';
        let mut best_score = 0.0f32;
        for template in &self.templates {
            let dot = sample
                .iter()
                .zip(&template.normalized)
                .map(|(left, right)| left * right)
                .sum::<f32>();
            let score = (dot / (sample_norm * template.norm)).clamp(0.0, 1.0);
            if score > best_score {
                best_score = score;
                best_character = template.character;
            }
        }
        (best_character, best_score)
    }
}

struct FontFace {
    data: Vec<u8>,
}

pub struct SystemFontRenderer {
    faces: Vec<FontFace>,
    scale: Mutex<ScaleContext>,
}

impl SystemFontRenderer {
    pub fn load() -> Result<Self, String> {
        let mut faces = Vec::new();
        for path in FONT_PATHS {
            let Ok(data) = std::fs::read(path) else {
                continue;
            };
            if data.is_empty() || data.len() > 64 * 1024 * 1024 {
                continue;
            }
            if FontRef::from_index(&data, 0).is_some() {
                faces.push(FontFace { data });
            }
        }
        if faces.is_empty() {
            return Err("No usable local font was found in the supported OS font paths".to_owned());
        }
        Ok(Self {
            faces,
            scale: Mutex::new(ScaleContext::new()),
        })
    }
}

impl templates::TemplateRenderer for SystemFontRenderer {
    fn face_count(&self) -> usize {
        self.faces.len()
    }

    fn render_char(
        &self,
        face: usize,
        character: char,
        pixels: u32,
    ) -> Option<templates::RenderedGlyph> {
        let data = &self.faces.get(face)?.data;
        let font = FontRef::from_index(data, 0)?;
        let glyph_id = font.charmap().map(character);
        if glyph_id == 0 {
            return None;
        }

        let mut scale_context = self.scale.lock().ok()?;
        let mut scaler = scale_context
            .builder(font)
            .size(pixels as f32)
            .hint(true)
            .build();
        let mut renderer = Render::new(FONT_SOURCES);
        renderer.format(Format::Alpha);
        let image = renderer.render(&mut scaler, glyph_id)?;
        let width = usize::try_from(image.placement.width).ok()?;
        let height = usize::try_from(image.placement.height).ok()?;
        if width == 0
            || height == 0
            || width.checked_mul(height) != Some(image.data.len())
        {
            return None;
        }

        let data = image.data.into_iter().map(|alpha| 255 - alpha).collect();
        Some(templates::RenderedGlyph {
            width,
            height,
            data,
            baseline: image.placement.top as f32,
        })
    }
}

fn vector_norm(vector: &[f32]) -> f32 {
    vector.iter().map(|value| value * value).sum::<f32>().sqrt()
}

/// Converts a grayscale image to a dark-ink mask using Otsu thresholding.
/// If dark pixels dominate, polarity is treated as light text on a dark surface.
fn binarize(gray: &[u8], width: usize, height: usize) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width.checked_mul(height) != Some(gray.len()) {
        return None;
    }
    let mut histogram = [0u64; 256];
    for &pixel in gray {
        histogram[pixel as usize] += 1;
    }
    let total = gray.len() as u64;
    let total_sum = histogram
        .iter()
        .enumerate()
        .map(|(level, count)| level as u64 * *count)
        .sum::<u64>();

    let mut background_weight = 0u64;
    let mut background_sum = 0u64;
    let mut best_variance = -1.0f64;
    let mut threshold = 127u8;
    for (level, count) in histogram.iter().enumerate() {
        background_weight += *count;
        if background_weight == 0 {
            continue;
        }
        let foreground_weight = total - background_weight;
        if foreground_weight == 0 {
            break;
        }
        background_sum += level as u64 * *count;
        let background_mean = background_sum as f64 / background_weight as f64;
        let foreground_mean =
            (total_sum - background_sum) as f64 / foreground_weight as f64;
        let delta = background_mean - foreground_mean;
        let variance = background_weight as f64
            * foreground_weight as f64
            * delta
            * delta;
        if variance > best_variance {
            best_variance = variance;
            threshold = level as u8;
        }
    }

    let dark_count = gray.iter().filter(|&&pixel| pixel <= threshold).count();
    let light_text = dark_count > gray.len() / 2;
    Some(
        gray.iter()
            .map(|&pixel| {
                let ink = if light_text {
                    pixel > threshold
                } else {
                    pixel <= threshold
                };
                if ink { 0 } else { 255 }
            })
            .collect(),
    )
}

fn line_bands(mask: &[u8], width: usize, height: usize) -> Vec<(usize, usize)> {
    let mut bands = Vec::new();
    let mut current: Option<(usize, usize)> = None;
    for y in 0..height {
        let active = mask[y * width..(y + 1) * width].iter().any(|&pixel| pixel == 0);
        if active {
            match current {
                Some((start, end)) if y.saturating_sub(end) <= MAX_LINE_GAP + 1 => {
                    current = Some((start, y + 1));
                }
                Some(previous) => {
                    bands.push(previous);
                    current = Some((y, y + 1));
                }
                None => current = Some((y, y + 1)),
            }
        }
    }
    if let Some(last) = current {
        bands.push(last);
    }
    bands
}

fn column_runs(
    mask: &[u8],
    width: usize,
    y0: usize,
    y1: usize,
) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut start = None;
    for x in 0..width {
        let active = (y0..y1).any(|y| mask[y * width + x] == 0);
        match (start, active) {
            (None, true) => start = Some(x),
            (Some(left), false) => {
                runs.push((left, x));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(left) = start {
        runs.push((left, width));
    }
    runs
}

fn glyph_vertical_bounds(
    mask: &[u8],
    width: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
) -> Option<(usize, usize)> {
    let mut top = y1;
    let mut bottom = y0;
    for y in y0..y1 {
        if mask[y * width + x0..y * width + x1]
            .iter()
            .any(|&pixel| pixel == 0)
        {
            top = top.min(y);
            bottom = y + 1;
        }
    }
    (top < bottom).then_some((top, bottom))
}

fn extract_glyph(
    mask: &[u8],
    image_width: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> Vec<u8> {
    let width = x1 - x0;
    let height = y1 - y0;
    let mut glyph = Vec::with_capacity(width * height);
    for y in y0..y1 {
        glyph.extend_from_slice(&mask[y * image_width + x0..y * image_width + x1]);
    }
    glyph
}

/// Centers the glyph in a fixed aspect-preserving comparison grid.
fn normalize_glyph(pixels: &[u8], width: usize, height: usize) -> Option<Vec<f32>> {
    if width == 0 || height == 0 || width.checked_mul(height) != Some(pixels.len()) {
        return None;
    }

    let mut left = width;
    let mut top = height;
    let mut right = 0usize;
    let mut bottom = 0usize;
    for y in 0..height {
        for x in 0..width {
            if pixels[y * width + x] < 128 {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x + 1);
                bottom = bottom.max(y + 1);
            }
        }
    }
    if left >= right || top >= bottom {
        return None;
    }

    let glyph_width = right - left;
    let glyph_height = bottom - top;
    let scale = (GRID_WIDTH as f32 / glyph_width as f32)
        .min(GRID_HEIGHT as f32 / glyph_height as f32);
    let target_width = ((glyph_width as f32 * scale).round() as usize)
        .clamp(1, GRID_WIDTH);
    let target_height = ((glyph_height as f32 * scale).round() as usize)
        .clamp(1, GRID_HEIGHT);
    let offset_x = (GRID_WIDTH - target_width) / 2;
    let offset_y = (GRID_HEIGHT - target_height) / 2;
    let mut output = vec![0.0f32; GRID_WIDTH * GRID_HEIGHT];

    for target_y in 0..target_height {
        for target_x in 0..target_width {
            let source_x = left
                + (((target_x as f32 + 0.5) / scale).floor() as usize).min(glyph_width - 1);
            let source_y = top
                + (((target_y as f32 + 0.5) / scale).floor() as usize).min(glyph_height - 1);
            let ink = if pixels[source_y * width + source_x] < 128 {
                1.0
            } else {
                0.0
            };
            output[(offset_y + target_y) * GRID_WIDTH + offset_x + target_x] = ink;
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use templates::{RenderedGlyph, TemplateRenderer};

    struct PixelFont;

    fn glyph_rows(character: char) -> Option<[&'static str; 7]> {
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

        fn render_char(&self, _face: usize, character: char, _pixels: u32) -> Option<RenderedGlyph> {
            let rows = glyph_rows(character)?;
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
    fn synthetic_font_round_trip_returns_boxes_and_scores() {
        let engine = TemplateOcr::with_renderer(&PixelFont).unwrap();
        let first = PixelFont.render_char(0, 'H', 18).unwrap();
        let second = PixelFont.render_char(0, 'i', 18).unwrap();
        let width = 56usize;
        let height = 36usize;
        let mut pixels = vec![255u8; width * height];
        for (glyph, left) in [(first, 0usize), (second, 10usize)] {
            for y in 0..glyph.height {
                for x in 0..glyph.width {
                    pixels[(y + 4) * width + left + x] =
                        glyph.data[y * glyph.width + x];
                }
            }
        }

        let result = engine.recognize(&GrayImage {
            width,
            height,
            data: pixels,
        });
        assert_eq!(result.lines.len(), 1);
        assert_eq!(result.lines[0].text, "Hi");
        assert_eq!(result.lines[0].chars.len(), 2);
        assert!(result.lines[0].chars.iter().all(|character| {
            character.score >= 0.99
                && character.x0 < character.x1
                && character.y0 < character.y1
                && character.x1 <= width
                && character.y1 <= height
        }));
    }

    #[test]
    fn invalid_grayscale_buffer_returns_empty_result() {
        let engine = TemplateOcr::with_renderer(&PixelFont).unwrap();
        let result = engine.recognize(&GrayImage {
            width: 20,
            height: 20,
            data: vec![255; 12],
        });
        assert!(result.lines.is_empty());
    }
}
