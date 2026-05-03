use crate::assets::AssetTemplate;
use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba, RgbaImage};
use std::path::{Path, PathBuf};

// ────────────────────────────────────────────────────────────────────────────────
// Public enums matching the original UWP app's options
// ────────────────────────────────────────────────────────────────────────────────

/// Resampling filter for resizing the source image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResampleFilter {
    Nearest,
    Triangle,
    CatmullRom,
    Gaussian,
    Lanczos3,
}

impl ResampleFilter {
    pub fn to_image_filter(self) -> image::imageops::FilterType {
        match self {
            ResampleFilter::Nearest => image::imageops::FilterType::Nearest,
            ResampleFilter::Triangle => image::imageops::FilterType::Triangle,
            ResampleFilter::CatmullRom => image::imageops::FilterType::CatmullRom,
            ResampleFilter::Gaussian => image::imageops::FilterType::Gaussian,
            ResampleFilter::Lanczos3 => image::imageops::FilterType::Lanczos3,
        }
    }
}

/// Pixel blending mode — how the source is composited onto the background.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Add,
    Darken,
    Lighten,
}

/// Alpha composition mode (Porter-Duff).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaMode {
    SrcOver,
    Src,
    SrcOut,
    DestOver,
    DestAtop,
    Xor,
}

/// PNG compression level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PngCompression {
    None,       // fastest, largest files
    Fast,       // speed priority
    Default,    // balanced
    Best,       // smallest files
}

// ────────────────────────────────────────────────────────────────────────────────
// Pipeline engine
// ────────────────────────────────────────────────────────────────────────────────

/// Configuration for generating a single asset.
#[derive(Debug, Clone)]
pub struct AssetConfig {
    pub template: AssetTemplate,
    pub top_padding: u32,
    pub bottom_padding: u32,
    pub background_color: Option<Rgba<u8>>,
    pub resampler: ResampleFilter,
    pub blend_mode: BlendMode,
    pub alpha_mode: AlphaMode,
    pub compression: PngCompression,
}

impl Default for AssetConfig {
    fn default() -> Self {
        AssetConfig {
            template: AssetTemplate::new("default", 100, 100, "scale-100".into(), crate::assets::AssetCategory::AppIcon, false),
            top_padding: 0,
            bottom_padding: 0,
            background_color: None,
            resampler: ResampleFilter::Lanczos3,
            blend_mode: BlendMode::Normal,
            alpha_mode: AlphaMode::SrcOver,
            compression: PngCompression::Default,
        }
    }
}

/// Generate one asset image from the source, write it to `output_dir`.
pub fn generate_asset(
    source: &DynamicImage,
    config: &AssetConfig,
    output_dir: &Path,
) -> Result<PathBuf, PipelineError> {
    let t = &config.template;
    let (tp, bp) = t.clamp_padding(config.top_padding, config.bottom_padding);

    // 1. Create background canvas
    let bg_color = config.background_color.unwrap_or(Rgba([0, 0, 0, 0]));
    let mut canvas: RgbaImage = ImageBuffer::from_pixel(t.width, t.height, bg_color);

    // 2. Determine content area
    let content_w = t.content_width();
    let content_h = t.content_height(tp, bp);

    if content_w == 0 || content_h == 0 {
        // Nothing to draw — save blank canvas
        return save_png(&canvas, output_dir, &t.filename, config.compression);
    }

    // 3. Resize source to fit within content area while preserving aspect ratio
    let (src_w, src_h) = source.dimensions();
    let scale = (content_w as f64 / src_w as f64).min(content_h as f64 / src_h as f64).min(1.0);
    let new_w = (src_w as f64 * scale).round() as u32;
    let new_h = (src_h as f64 * scale).round() as u32;

    if new_w == 0 || new_h == 0 {
        return save_png(&canvas, output_dir, &t.filename, config.compression);
    }

    let resized = source.resize_exact(new_w, new_h, config.resampler.to_image_filter());

    // 4. Compute centering offset
    let left = (t.width - new_w) / 2;
    let top = tp + (content_h - new_h) / 2;

    // 5. Blend resized image onto canvas
    blend_onto(&mut canvas, &resized.to_rgba8(), left, top, config.blend_mode, config.alpha_mode);

    // 6. Save
    save_png(&canvas, output_dir, &t.filename, config.compression)
}

// ────────────────────────────────────────────────────────────────────────────────
// Pixel blending
// ────────────────────────────────────────────────────────────────────────────────

fn blend_onto(
    canvas: &mut RgbaImage,
    overlay: &RgbaImage,
    offset_x: u32,
    offset_y: u32,
    blend: BlendMode,
    alpha_mode: AlphaMode,
) {
    let (cw, ch) = canvas.dimensions();
    let (ow, oh) = overlay.dimensions();

    for y in 0..oh {
        let cy = offset_y + y;
        if cy >= ch {
            continue;
        }
        for x in 0..ow {
            let cx = offset_x + x;
            if cx >= cw {
                continue;
            }
            let src = *overlay.get_pixel(x, y);
            let dst = *canvas.get_pixel(cx, cy);

            let result = blend_pixel(src, dst, blend, alpha_mode);
            canvas.put_pixel(cx, cy, result);
        }
    }
}

/// Blend one source pixel onto one destination pixel.
fn blend_pixel(src: Rgba<u8>, dst: Rgba<u8>, blend: BlendMode, alpha_mode: AlphaMode) -> Rgba<u8> {
    // Normalise to f64 in 0..1
    let s = channels_f64(src);
    let d = channels_f64(dst);

    let blended = match blend {
        BlendMode::Normal => s,
        BlendMode::Multiply => [s[0] * d[0], s[1] * d[1], s[2] * d[2], s[3]],
        BlendMode::Screen => [
            1.0 - (1.0 - s[0]) * (1.0 - d[0]),
            1.0 - (1.0 - s[1]) * (1.0 - d[1]),
            1.0 - (1.0 - s[2]) * (1.0 - d[2]),
            s[3],
        ],
        BlendMode::Overlay => [
            if d[0] < 0.5 { 2.0 * s[0] * d[0] } else { 1.0 - 2.0 * (1.0 - s[0]) * (1.0 - d[0]) },
            if d[1] < 0.5 { 2.0 * s[1] * d[1] } else { 1.0 - 2.0 * (1.0 - s[1]) * (1.0 - d[1]) },
            if d[2] < 0.5 { 2.0 * s[2] * d[2] } else { 1.0 - 2.0 * (1.0 - s[2]) * (1.0 - d[2]) },
            s[3],
        ],
        BlendMode::Add => [
            (s[0] + d[0]).min(1.0),
            (s[1] + d[1]).min(1.0),
            (s[2] + d[2]).min(1.0),
            s[3],
        ],
        BlendMode::Darken => [
            s[0].min(d[0]),
            s[1].min(d[1]),
            s[2].min(d[2]),
            s[3],
        ],
        BlendMode::Lighten => [
            s[0].max(d[0]),
            s[1].max(d[1]),
            s[2].max(d[2]),
            s[3],
        ],
    };

    // Porter-Duff alpha compositing
    let result = match alpha_mode {
        AlphaMode::SrcOver => composite_src_over(blended, d),
        AlphaMode::Src => blended,
        AlphaMode::SrcOut => {
            let inv_da = 1.0 - d[3];
            [blended[0] * inv_da, blended[1] * inv_da, blended[2] * inv_da, blended[3] * inv_da]
        }
        AlphaMode::DestOver => composite_dest_over(blended, d),
        AlphaMode::DestAtop => {
            let da = d[3];
            let sa = blended[3];
            let inv_sa = 1.0 - sa;
            [
                blended[0] * da + d[0] * inv_sa,
                blended[1] * da + d[1] * inv_sa,
                blended[2] * da + d[2] * inv_sa,
                sa * da + d[3] * inv_sa,
            ]
        }
        AlphaMode::Xor => {
            let sa = blended[3];
            let da = d[3];
            [
                blended[0] * (1.0 - da) + d[0] * (1.0 - sa),
                blended[1] * (1.0 - da) + d[1] * (1.0 - sa),
                blended[2] * (1.0 - da) + d[2] * (1.0 - sa),
                sa * (1.0 - da) + da * (1.0 - sa),
            ]
        }
    };

    from_f64(result)
}

fn composite_src_over(src: [f64; 4], dst: [f64; 4]) -> [f64; 4] {
    let sa = src[3];
    let inv_sa = 1.0 - sa;
    [
        src[0] + dst[0] * inv_sa,
        src[1] + dst[1] * inv_sa,
        src[2] + dst[2] * inv_sa,
        sa + dst[3] * inv_sa,
    ]
}

fn composite_dest_over(src: [f64; 4], dst: [f64; 4]) -> [f64; 4] {
    let da = dst[3];
    let inv_da = 1.0 - da;
    [
        dst[0] + src[0] * inv_da,
        dst[1] + src[1] * inv_da,
        dst[2] + src[2] * inv_da,
        da + src[3] * inv_da,
    ]
}

fn channels_f64(p: Rgba<u8>) -> [f64; 4] {
    [
        p[0] as f64 / 255.0,
        p[1] as f64 / 255.0,
        p[2] as f64 / 255.0,
        p[3] as f64 / 255.0,
    ]
}

fn from_f64(c: [f64; 4]) -> Rgba<u8> {
    Rgba([
        (c[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[3].clamp(0.0, 1.0) * 255.0).round() as u8,
    ])
}

// ────────────────────────────────────────────────────────────────────────────────
// Save helper
// ────────────────────────────────────────────────────────────────────────────────

fn save_png(
    img: &RgbaImage,
    output_dir: &Path,
    filename: &str,
    compression: PngCompression,
) -> Result<PathBuf, PipelineError> {
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    use image::DynamicImage;

    std::fs::create_dir_all(output_dir)?;
    let path = output_dir.join(filename);

    let (ct, ft) = match compression {
        PngCompression::None => (CompressionType::Best, FilterType::NoFilter),
        PngCompression::Fast => (CompressionType::Fast, FilterType::Sub),
        PngCompression::Default => (CompressionType::Default, FilterType::Paeth),
        PngCompression::Best => (CompressionType::Best, FilterType::Paeth),
    };

    let mut encoded = Vec::new();
    {
        let encoder = PngEncoder::new_with_quality(&mut encoded, ct, ft);
        let dyn_img = DynamicImage::ImageRgba8(img.clone());
        dyn_img.write_with_encoder(encoder)?;
    }
    std::fs::write(&path, encoded)?;
    Ok(path)
}

// ────────────────────────────────────────────────────────────────────────────────
// Error type
// ────────────────────────────────────────────────────────────────────────────────

#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Failed to save image: {0}")]
    Save(#[from] image::ImageError),
}

// ────────────────────────────────────────────────────────────────────────────────
// Helper: parse a hex color string like "#RRGGBB" or "#RRGGBBAA"
// ────────────────────────────────────────────────────────────────────────────────

pub fn parse_hex_color(s: &str) -> Result<Rgba<u8>, String> {
    let s = s.trim_start_matches('#');
    match s.len() {
        6 => {
            let r = u8::from_str_radix(&s[0..2], 16).map_err(|e| e.to_string())?;
            let g = u8::from_str_radix(&s[2..4], 16).map_err(|e| e.to_string())?;
            let b = u8::from_str_radix(&s[4..6], 16).map_err(|e| e.to_string())?;
            Ok(Rgba([r, g, b, 255]))
        }
        8 => {
            let r = u8::from_str_radix(&s[0..2], 16).map_err(|e| e.to_string())?;
            let g = u8::from_str_radix(&s[2..4], 16).map_err(|e| e.to_string())?;
            let b = u8::from_str_radix(&s[4..6], 16).map_err(|e| e.to_string())?;
            let a = u8::from_str_radix(&s[6..8], 16).map_err(|e| e.to_string())?;
            Ok(Rgba([r, g, b, a]))
        }
        _ => Err("color must be 6 or 8 hex digits (e.g. #FF0000 or #FF0000FF)".into()),
    }
}
