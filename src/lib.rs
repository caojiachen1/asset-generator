pub mod assets;
pub mod pipeline;

use assets::{all_templates, AssetCategory, AssetTemplate};
use image::DynamicImage;
use pipeline::{parse_hex_color, AlphaMode, AssetConfig, BlendMode, PngCompression, ResampleFilter};
use std::path::{Path, PathBuf};

/// Top-level configuration for the asset generator.
///
/// # Example
///
/// ```no_run
/// use asset_generator::AssetGenerator;
///
/// let gen = AssetGenerator::new("logo.png")
///     .unwrap()
///     .with_output_dir("output")
///     .with_background_hex("#00000000");
///
/// let files = gen.generate_all().unwrap();
/// println!("Generated {} files", files.len());
/// ```
pub struct AssetGenerator {
    source: DynamicImage,
    output_dir: PathBuf,
    background_color: Option<image::Rgba<u8>>,
    resampler: ResampleFilter,
    blend_mode: BlendMode,
    alpha_mode: AlphaMode,
    compression: PngCompression,
    padding_top: Option<u32>,
    padding_bottom: Option<u32>,
    /// If true, use the template-recommended padding. Overridden by explicit padding setters.
    use_recommended_padding: bool,
    /// Only generate assets for these categories (empty = all).
    categories: Vec<AssetCategory>,
}

impl AssetGenerator {
    /// Create a new generator from a source image file path.
    pub fn new(source_path: impl AsRef<Path>) -> Result<Self, GeneratorError> {
        let source = image::open(source_path.as_ref())
            .map_err(|e| GeneratorError::Source(format!("Cannot open source image: {}", e)))?;
        Ok(AssetGenerator {
            source,
            output_dir: PathBuf::from("assets"),
            background_color: None,
            resampler: ResampleFilter::Lanczos3,
            blend_mode: BlendMode::Normal,
            alpha_mode: AlphaMode::SrcOver,
            compression: PngCompression::Default,
            padding_top: None,
            padding_bottom: None,
            use_recommended_padding: true,
            categories: Vec::new(),
        })
    }

    /// Create a new generator from an in-memory image.
    pub fn from_image(source: DynamicImage) -> Self {
        AssetGenerator {
            source,
            output_dir: PathBuf::from("assets"),
            background_color: None,
            resampler: ResampleFilter::Lanczos3,
            blend_mode: BlendMode::Normal,
            alpha_mode: AlphaMode::SrcOver,
            compression: PngCompression::Default,
            padding_top: None,
            padding_bottom: None,
            use_recommended_padding: true,
            categories: Vec::new(),
        }
    }

    /// Set the output directory.
    pub fn with_output_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.output_dir = dir.into();
        self
    }

    /// Set a solid background color from Rgba.
    pub fn with_background_color(mut self, color: image::Rgba<u8>) -> Self {
        self.background_color = Some(color);
        self.use_recommended_padding = false;
        self
    }

    /// Set background from a hex string like "#FF0000" or "#00000000".
    ///
    /// Panics if the hex string is invalid.
    pub fn with_background_hex(mut self, hex: &str) -> Self {
        let color = parse_hex_color(hex).expect("invalid hex color");
        self.background_color = Some(color);
        self.use_recommended_padding = false;
        self
    }

    /// Use a transparent background (default — no background fill).
    pub fn with_transparent_background(mut self) -> Self {
        self.background_color = Some(image::Rgba([0, 0, 0, 0]));
        self
    }

    /// Set the resampling filter.
    pub fn with_resampler(mut self, filter: ResampleFilter) -> Self {
        self.resampler = filter;
        self
    }

    /// Set the pixel blending mode.
    pub fn with_blend_mode(mut self, mode: BlendMode) -> Self {
        self.blend_mode = mode;
        self
    }

    /// Set the alpha composition mode.
    pub fn with_alpha_mode(mut self, mode: AlphaMode) -> Self {
        self.alpha_mode = mode;
        self
    }

    /// Set PNG compression level.
    pub fn with_compression(mut self, level: PngCompression) -> Self {
        self.compression = level;
        self
    }

    /// Set explicit top and bottom padding (in pixels). Overrides recommended padding.
    pub fn with_padding(mut self, top: u32, bottom: u32) -> Self {
        self.padding_top = Some(top);
        self.padding_bottom = Some(bottom);
        self.use_recommended_padding = false;
        self
    }

    /// Filter to only generate assets for the given categories.
    pub fn with_categories(mut self, categories: Vec<AssetCategory>) -> Self {
        self.categories = categories;
        self
    }

    /// Generate all 51 assets, returning the list of saved file paths.
    pub fn generate_all(&self) -> Result<Vec<PathBuf>, GeneratorError> {
        let templates: Vec<AssetTemplate> = if self.categories.is_empty() {
            all_templates()
        } else {
            all_templates()
                .into_iter()
                .filter(|t| self.categories.contains(&t.category))
                .collect()
        };
        self.generate_templates(&templates)
    }

    /// Generate assets for a single category.
    pub fn generate_category(&self, category: AssetCategory) -> Result<Vec<PathBuf>, GeneratorError> {
        let templates: Vec<AssetTemplate> = all_templates()
            .into_iter()
            .filter(|t| t.category == category)
            .collect();
        self.generate_templates(&templates)
    }

    /// Generate a custom set of templates.
    pub fn generate_templates(&self, templates: &[AssetTemplate]) -> Result<Vec<PathBuf>, GeneratorError> {
        let mut saved = Vec::with_capacity(templates.len());

        for template in templates {
            let (tp, bp) = if let (Some(t), Some(b)) = (self.padding_top, self.padding_bottom) {
                (t, b)
            } else if self.use_recommended_padding {
                template.recommended_padding()
            } else {
                (0, 0)
            };

            let config = AssetConfig {
                template: template.clone(),
                top_padding: tp,
                bottom_padding: bp,
                background_color: self.background_color,
                resampler: self.resampler,
                blend_mode: self.blend_mode,
                alpha_mode: self.alpha_mode,
                compression: self.compression,
            };

            let path = pipeline::generate_asset(&self.source, &config, &self.output_dir)?;
            saved.push(path);
        }

        Ok(saved)
    }

    /// Return a reference to the loaded source image.
    pub fn source_image(&self) -> &DynamicImage {
        &self.source
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GeneratorError {
    #[error("Source image error: {0}")]
    Source(String),
    #[error("Pipeline error: {0}")]
    Pipeline(#[from] pipeline::PipelineError),
}
