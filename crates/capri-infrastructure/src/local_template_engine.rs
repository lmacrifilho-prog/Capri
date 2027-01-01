//! Capri's self-contained CPU template OCR prototype.
//!
//! This implementation is intentionally narrow: fixed local system-font
//! candidates, Latin/Portuguese glyphs, grayscale input, no model files,
//! no downloader, no image persistence, and no network dependencies.
//! It uses safe OpenType outline parsing and a Capri-owned scanline rasterizer.
//! The OCR segmentation, rasterization, and matching code is maintained in Capri.

use skrifa::{
    instance::{LocationRef, Size},
    outline::{DrawSettings, OutlinePen},
    FontRef, MetadataProvider,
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
    }

    pub trait TemplateRenderer: Send + Sync {
        fn face_count(&self) -> usize;
        fn render_char(&self, face: usize, character: char, pixels: u32) -> Option<RenderedGlyph>;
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
                    let Some(normalized) = normalize_glyph(&glyph.data, glyph.width, glyph.height)
                    else {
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
                let Some((y0, y1)) =
                    glyph_vertical_bounds(&mask, gray.width, x0, x1, line_y0, line_y1)
                else {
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
}

impl SystemFontRenderer {
    pub fn load() -> Result<Self, String> {
        let mut faces = Vec::new();
        let mut total_bytes = 0usize;
        for path in FONT_PATHS {
            let Ok(data) = std::fs::read(path) else {
                continue;
            };
            if data.is_empty() || data.len() > 64 * 1024 * 1024 {
                continue;
            }
            let Some(next_total) = total_bytes.checked_add(data.len()) else {
                continue;
            };
            if next_total > 128 * 1024 * 1024 {
                continue;
            }
            if FontRef::from_index(&data, 0).is_ok() {
                total_bytes = next_total;
                faces.push(FontFace { data });
            }
        }
        if faces.is_empty() {
            return Err("No usable local font was found in the supported OS font paths".to_owned());
        }
        Ok(Self { faces })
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
        let font = FontRef::from_index(data, 0).ok()?;
        let glyph_id = font.charmap().map_unicode(character)?;
        let outline = font.outline_glyphs().get(glyph_id)?;
        let mut pen = GlyphOutlinePen::default();
        outline
            .draw(
                DrawSettings::unhinted(Size::new(pixels as f32), LocationRef::default()),
                &mut pen,
            )
            .ok()?;
        pen.rasterize()
    }
}

const MAX_OUTLINE_SEGMENTS: usize = 4_096;
const MAX_FLATTENED_EDGES: usize = 8_192;
const MAX_GLYPH_SIDE: usize = 256;
const MAX_GLYPH_PIXELS: usize = 65_536;
const VERTICAL_SAMPLES: usize = 4;

#[derive(Debug, Clone, Copy)]
struct GlyphPoint {
    x: f32,
    y: f32,
}

impl GlyphPoint {
    fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    fn distance(self, other: Self) -> f32 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

#[derive(Debug, Clone, Copy)]
enum OutlineSegment {
    Line(GlyphPoint, GlyphPoint),
    Quad(GlyphPoint, GlyphPoint, GlyphPoint),
    Cubic(GlyphPoint, GlyphPoint, GlyphPoint, GlyphPoint),
}

#[derive(Debug, Clone, Copy)]
struct RasterEdge {
    start: GlyphPoint,
    end: GlyphPoint,
}

#[derive(Default)]
struct GlyphOutlinePen {
    segments: Vec<OutlineSegment>,
    current: Option<GlyphPoint>,
    contour_start: Option<GlyphPoint>,
    overflow: bool,
}

impl GlyphOutlinePen {
    fn push(&mut self, segment: OutlineSegment) {
        if self.segments.len() >= MAX_OUTLINE_SEGMENTS {
            self.overflow = true;
            return;
        }
        self.segments.push(segment);
    }

    fn close_contour(&mut self) {
        if let (Some(current), Some(start)) = (self.current.take(), self.contour_start.take()) {
            if current.distance(start) > f32::EPSILON {
                self.push(OutlineSegment::Line(current, start));
            }
        }
    }

    fn flatten(&self) -> Option<Vec<RasterEdge>> {
        if self.overflow {
            return None;
        }
        let mut edges = Vec::new();
        for segment in &self.segments {
            match *segment {
                OutlineSegment::Line(start, end) => push_edge(&mut edges, start, end)?,
                OutlineSegment::Quad(start, control, end) => {
                    let estimate = start.distance(control) + control.distance(end);
                    let steps = ((estimate / 1.5).ceil() as usize).clamp(2, 16);
                    let mut previous = start;
                    for step in 1..=steps {
                        let t = step as f32 / steps as f32;
                        let u = 1.0 - t;
                        let point = GlyphPoint {
                            x: u * u * start.x + 2.0 * u * t * control.x + t * t * end.x,
                            y: u * u * start.y + 2.0 * u * t * control.y + t * t * end.y,
                        };
                        push_edge(&mut edges, previous, point)?;
                        previous = point;
                    }
                }
                OutlineSegment::Cubic(start, control0, control1, end) => {
                    let estimate = start.distance(control0)
                        + control0.distance(control1)
                        + control1.distance(end);
                    let steps = ((estimate / 1.5).ceil() as usize).clamp(3, 24);
                    let mut previous = start;
                    for step in 1..=steps {
                        let t = step as f32 / steps as f32;
                        let u = 1.0 - t;
                        let point = GlyphPoint {
                            x: u * u * u * start.x
                                + 3.0 * u * u * t * control0.x
                                + 3.0 * u * t * t * control1.x
                                + t * t * t * end.x,
                            y: u * u * u * start.y
                                + 3.0 * u * u * t * control0.y
                                + 3.0 * u * t * t * control1.y
                                + t * t * t * end.y,
                        };
                        push_edge(&mut edges, previous, point)?;
                        previous = point;
                    }
                }
            }
        }
        (!edges.is_empty()).then_some(edges)
    }

    fn rasterize(&self) -> Option<templates::RenderedGlyph> {
        let edges = self.flatten()?;
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for edge in &edges {
            for point in [edge.start, edge.end] {
                if !point.is_finite() {
                    return None;
                }
                min_x = min_x.min(point.x);
                min_y = min_y.min(point.y);
                max_x = max_x.max(point.x);
                max_y = max_y.max(point.y);
            }
        }
        let span_x = max_x - min_x;
        let span_y = max_y - min_y;
        if !span_x.is_finite() || !span_y.is_finite() || span_x <= 0.0 || span_y <= 0.0 {
            return None;
        }

        let width = (span_x.ceil() as usize).checked_add(2)?;
        let height = (span_y.ceil() as usize).checked_add(2)?;
        let pixel_count = width.checked_mul(height)?;
        if width > MAX_GLYPH_SIDE || height > MAX_GLYPH_SIDE || pixel_count > MAX_GLYPH_PIXELS {
            return None;
        }

        let mut coverage = vec![0.0f32; pixel_count];
        let mut crossings = Vec::with_capacity(edges.len());
        for y in 0..height {
            for sample in 0..VERTICAL_SAMPLES {
                let scan_y = y as f32 + (sample as f32 + 0.5) / VERTICAL_SAMPLES as f32;
                crossings.clear();
                for edge in &edges {
                    let x0 = edge.start.x - min_x + 1.0;
                    let y0 = max_y - edge.start.y + 1.0;
                    let x1 = edge.end.x - min_x + 1.0;
                    let y1 = max_y - edge.end.y + 1.0;
                    let direction = if y0 <= scan_y && scan_y < y1 {
                        1
                    } else if y1 <= scan_y && scan_y < y0 {
                        -1
                    } else {
                        0
                    };
                    if direction != 0 {
                        let x = x0 + (scan_y - y0) * (x1 - x0) / (y1 - y0);
                        if x.is_finite() {
                            crossings.push((x, direction));
                        }
                    }
                }

                crossings.sort_by(|left, right| left.0.total_cmp(&right.0));
                let mut winding = 0i32;
                let mut span_start = None;
                let mut index = 0usize;
                while index < crossings.len() {
                    let x = crossings[index].0;
                    let mut delta = 0i32;
                    while index < crossings.len() && (crossings[index].0 - x).abs() <= 0.0001 {
                        delta += crossings[index].1;
                        index += 1;
                    }
                    let previous_winding = winding;
                    winding += delta;
                    if previous_winding == 0 && winding != 0 {
                        span_start = Some(x);
                    } else if previous_winding != 0 && winding == 0 {
                        if let Some(start) = span_start.take() {
                            fill_span(
                                &mut coverage,
                                width,
                                y,
                                start,
                                x,
                                VERTICAL_SAMPLES as f32,
                            );
                        }
                    }
                }
            }
        }

        let data = coverage
            .into_iter()
            .map(|value| (255.0 - value.clamp(0.0, 1.0) * 255.0).round() as u8)
            .collect();
        Some(templates::RenderedGlyph { width, height, data })
    }
}

impl OutlinePen for GlyphOutlinePen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.close_contour();
        let point = GlyphPoint { x, y };
        if !point.is_finite() {
            self.overflow = true;
            return;
        }
        self.current = Some(point);
        self.contour_start = Some(point);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let point = GlyphPoint { x, y };
        if !point.is_finite() {
            self.overflow = true;
            return;
        }
        if let Some(start) = self.current {
            self.push(OutlineSegment::Line(start, point));
            self.current = Some(point);
        }
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        let control = GlyphPoint { x: cx0, y: cy0 };
        let end = GlyphPoint { x, y };
        if !control.is_finite() || !end.is_finite() {
            self.overflow = true;
            return;
        }
        if let Some(start) = self.current {
            self.push(OutlineSegment::Quad(start, control, end));
            self.current = Some(end);
        }
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        let control0 = GlyphPoint { x: cx0, y: cy0 };
        let control1 = GlyphPoint { x: cx1, y: cy1 };
        let end = GlyphPoint { x, y };
        if !control0.is_finite() || !control1.is_finite() || !end.is_finite() {
            self.overflow = true;
            return;
        }
        if let Some(start) = self.current {
            self.push(OutlineSegment::Cubic(start, control0, control1, end));
            self.current = Some(end);
        }
    }

    fn close(&mut self) {
        self.close_contour();
    }
}

fn push_edge(edges: &mut Vec<RasterEdge>, start: GlyphPoint, end: GlyphPoint) -> Option<()> {
    if edges.len() >= MAX_FLATTENED_EDGES || !start.is_finite() || !end.is_finite() {
        return None;
    }
    if start.distance(end) > f32::EPSILON {
        edges.push(RasterEdge { start, end });
    }
    Some(())
}

fn fill_span(
    coverage: &mut [f32],
    width: usize,
    row: usize,
    start: f32,
    end: f32,
    vertical_samples: f32,
) {
    let left = start.clamp(0.0, width as f32);
    let right = end.clamp(0.0, width as f32);
    if right <= left {
        return;
    }
    let first = left.floor() as usize;
    let last = right.ceil().min(width as f32) as usize;
    for x in first..last {
        let overlap = right.min(x as f32 + 1.0) - left.max(x as f32);
        if overlap > 0.0 {
            coverage[row * width + x] += overlap / vertical_samples;
        }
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
        let foreground_mean = (total_sum - background_sum) as f64 / foreground_weight as f64;
        let delta = background_mean - foreground_mean;
        let variance = background_weight as f64 * foreground_weight as f64 * delta * delta;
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
        let active = mask[y * width..(y + 1) * width].contains(&0);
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

fn column_runs(mask: &[u8], width: usize, y0: usize, y1: usize) -> Vec<(usize, usize)> {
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
        if mask[y * width + x0..y * width + x1].contains(&0) {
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
    let scale =
        (GRID_WIDTH as f32 / glyph_width as f32).min(GRID_HEIGHT as f32 / glyph_height as f32);
    let target_width = ((glyph_width as f32 * scale).round() as usize).clamp(1, GRID_WIDTH);
    let target_height = ((glyph_height as f32 * scale).round() as usize).clamp(1, GRID_HEIGHT);
    let offset_x = (GRID_WIDTH - target_width) / 2;
    let offset_y = (GRID_HEIGHT - target_height) / 2;
    let mut output = vec![0.0f32; GRID_WIDTH * GRID_HEIGHT];

    for target_y in 0..target_height {
        for target_x in 0..target_width {
            let source_x =
                left + (((target_x as f32 + 0.5) / scale).floor() as usize).min(glyph_width - 1);
            let source_y =
                top + (((target_y as f32 + 0.5) / scale).floor() as usize).min(glyph_height - 1);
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

        fn render_char(
            &self,
            _face: usize,
            character: char,
            _pixels: u32,
        ) -> Option<RenderedGlyph> {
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
            })
        }
    }

    #[test]
    fn scanline_rasterizer_preserves_nonzero_winding_holes() {
        let mut pen = GlyphOutlinePen::default();
        pen.move_to(0.0, 0.0);
        pen.line_to(10.0, 0.0);
        pen.line_to(10.0, 10.0);
        pen.line_to(0.0, 10.0);
        pen.close();

        // Reverse contour direction to create a nonzero-winding counter.
        pen.move_to(3.0, 3.0);
        pen.line_to(3.0, 7.0);
        pen.line_to(7.0, 7.0);
        pen.line_to(7.0, 3.0);
        pen.close();

        let glyph = pen.rasterize().unwrap();
        assert!(glyph.data[glyph.width + 1] < 64);
        assert!(glyph.data[5 * glyph.width + 5] > 192);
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
                    pixels[(y + 4) * width + left + x] = glyph.data[y * glyph.width + x];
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
