use clap::{Parser, Subcommand, ValueEnum};
use asset_generator::{
    assets::AssetCategory,
    pipeline::{AlphaMode, BlendMode, PngCompression, ResampleFilter},
};

#[derive(Parser)]
#[command(
    name = "asset-gen",
    version,
    about = "Generate multi-resolution visual assets (tiles, icons, splash screens) from a single source PNG",
    long_about = "A CLI tool and library for generating 51 asset PNGs — Small/Medium/Wide/Large tiles, App Icons, Splash Screens, and Package Logos — from a single source image."
)]
pub struct Cli {
    /// Path to the source PNG image (required for generation, ignored for list/templates)
    #[arg(short, long)]
    pub input: Option<String>,

    /// Output directory for generated assets
    #[arg(short, long, default_value = "assets")]
    pub output: String,

    /// Background color as hex (#RRGGBB or #RRGGBBAA). Default is transparent.
    #[arg(short, long, default_value = "00000000")]
    pub background: String,

    /// Resampling filter
    #[arg(long, value_enum, default_value_t = FilterArg::Lanczos3)]
    pub resampler: FilterArg,

    /// Pixel blending mode
    #[arg(long, value_enum, default_value_t = BlendArg::Normal)]
    pub blend: BlendArg,

    /// Alpha compositing mode
    #[arg(long, value_enum, default_value_t = AlphaArg::SrcOver)]
    pub alpha: AlphaArg,

    /// PNG compression level
    #[arg(long, value_enum, default_value_t = CompressionArg::Default)]
    pub compression: CompressionArg,

    /// Override top padding (pixels). Default uses recommended padding (25% of height for tiles/splash, 0 for icons).
    #[arg(long)]
    pub top_padding: Option<u32>,

    /// Override bottom padding (pixels).
    #[arg(long)]
    pub bottom_padding: Option<u32>,

    /// Only generate assets for a specific category. Repeat for multiple.
    #[arg(long, value_enum)]
    pub category: Vec<CategoryArg>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// List all asset types
    List,
    /// List templates for a specific category
    Templates {
        #[arg(value_enum)]
        category: CategoryArg,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CategoryArg {
    #[value(name = "small-tile")]
    SmallTile,
    #[value(name = "medium-tile")]
    MediumTile,
    #[value(name = "wide-tile")]
    WideTile,
    #[value(name = "large-tile")]
    LargeTile,
    #[value(name = "app-icon")]
    AppIcon,
    #[value(name = "splash-screen")]
    SplashScreen,
    #[value(name = "package-logo")]
    PackageLogo,
}

impl From<CategoryArg> for AssetCategory {
    fn from(arg: CategoryArg) -> Self {
        match arg {
            CategoryArg::SmallTile => AssetCategory::SmallTile,
            CategoryArg::MediumTile => AssetCategory::MediumTile,
            CategoryArg::WideTile => AssetCategory::WideTile,
            CategoryArg::LargeTile => AssetCategory::LargeTile,
            CategoryArg::AppIcon => AssetCategory::AppIcon,
            CategoryArg::SplashScreen => AssetCategory::SplashScreen,
            CategoryArg::PackageLogo => AssetCategory::PackageLogo,
        }
    }
}

#[derive(Clone, ValueEnum)]
pub enum FilterArg {
    Nearest,
    Triangle,
    #[value(name = "catmull-rom")]
    CatmullRom,
    Gaussian,
    Lanczos3,
}

impl From<FilterArg> for ResampleFilter {
    fn from(arg: FilterArg) -> Self {
        match arg {
            FilterArg::Nearest => ResampleFilter::Nearest,
            FilterArg::Triangle => ResampleFilter::Triangle,
            FilterArg::CatmullRom => ResampleFilter::CatmullRom,
            FilterArg::Gaussian => ResampleFilter::Gaussian,
            FilterArg::Lanczos3 => ResampleFilter::Lanczos3,
        }
    }
}

#[derive(Clone, ValueEnum)]
pub enum BlendArg {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Add,
    Darken,
    Lighten,
}

impl From<BlendArg> for BlendMode {
    fn from(arg: BlendArg) -> Self {
        match arg {
            BlendArg::Normal => BlendMode::Normal,
            BlendArg::Multiply => BlendMode::Multiply,
            BlendArg::Screen => BlendMode::Screen,
            BlendArg::Overlay => BlendMode::Overlay,
            BlendArg::Add => BlendMode::Add,
            BlendArg::Darken => BlendMode::Darken,
            BlendArg::Lighten => BlendMode::Lighten,
        }
    }
}

#[derive(Clone, ValueEnum)]
pub enum AlphaArg {
    SrcOver,
    Src,
    SrcOut,
    DestOver,
    DestAtop,
    Xor,
}

impl From<AlphaArg> for AlphaMode {
    fn from(arg: AlphaArg) -> Self {
        match arg {
            AlphaArg::SrcOver => AlphaMode::SrcOver,
            AlphaArg::Src => AlphaMode::Src,
            AlphaArg::SrcOut => AlphaMode::SrcOut,
            AlphaArg::DestOver => AlphaMode::DestOver,
            AlphaArg::DestAtop => AlphaMode::DestAtop,
            AlphaArg::Xor => AlphaMode::Xor,
        }
    }
}

#[derive(Clone, ValueEnum)]
pub enum CompressionArg {
    None,
    Fast,
    Default,
    Best,
}

impl From<CompressionArg> for PngCompression {
    fn from(arg: CompressionArg) -> Self {
        match arg {
            CompressionArg::None => PngCompression::None,
            CompressionArg::Fast => PngCompression::Fast,
            CompressionArg::Default => PngCompression::Default,
            CompressionArg::Best => PngCompression::Best,
        }
    }
}
