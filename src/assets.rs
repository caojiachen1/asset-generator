/// Scale factor for generated assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScaleFactor {
    Scale100,
    Scale125,
    Scale150,
    Scale200,
    Scale400,
}

impl ScaleFactor {
    pub fn all() -> &'static [ScaleFactor] {
        &[
            ScaleFactor::Scale100,
            ScaleFactor::Scale125,
            ScaleFactor::Scale150,
            ScaleFactor::Scale200,
            ScaleFactor::Scale400,
        ]
    }

    pub fn multiplier(&self) -> f64 {
        match self {
            ScaleFactor::Scale100 => 1.0,
            ScaleFactor::Scale125 => 1.25,
            ScaleFactor::Scale150 => 1.5,
            ScaleFactor::Scale200 => 2.0,
            ScaleFactor::Scale400 => 4.0,
        }
    }

    pub fn suffix(&self) -> &'static str {
        match self {
            ScaleFactor::Scale100 => "scale-100",
            ScaleFactor::Scale125 => "scale-125",
            ScaleFactor::Scale150 => "scale-150",
            ScaleFactor::Scale200 => "scale-200",
            ScaleFactor::Scale400 => "scale-400",
        }
    }
}

/// The category of UWP asset to generate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetCategory {
    SmallTile,
    MediumTile,
    WideTile,
    LargeTile,
    AppIcon,
    SplashScreen,
    PackageLogo,
}

impl AssetCategory {
    pub fn all() -> &'static [AssetCategory] {
        &[
            AssetCategory::SmallTile,
            AssetCategory::MediumTile,
            AssetCategory::WideTile,
            AssetCategory::LargeTile,
            AssetCategory::AppIcon,
            AssetCategory::SplashScreen,
            AssetCategory::PackageLogo,
        ]
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            AssetCategory::SmallTile => "Small Tile",
            AssetCategory::MediumTile => "Medium Tile",
            AssetCategory::WideTile => "Wide Tile",
            AssetCategory::LargeTile => "Large Tile",
            AssetCategory::AppIcon => "App Icon",
            AssetCategory::SplashScreen => "Splash Screen",
            AssetCategory::PackageLogo => "Package Logo",
        }
    }
}

/// A single asset template: base name, dimensions, scale, and whether padding is recommended.
#[derive(Debug, Clone)]
pub struct AssetTemplate {
    pub base_name: &'static str,
    pub width: u32,
    pub height: u32,
    pub scale: Option<ScaleFactor>,
    pub variant_suffix: String,
    pub category: AssetCategory,
    pub padding_recommended: bool,
    pub filename: String,
}

impl AssetTemplate {
    pub fn new(
        base_name: &'static str,
        width: u32,
        height: u32,
        variant_suffix: String,
        category: AssetCategory,
        padding_recommended: bool,
    ) -> Self {
        let filename = format!("{}.{}.png", base_name, variant_suffix);
        AssetTemplate {
            base_name,
            width,
            height,
            scale: None,
            variant_suffix,
            category,
            padding_recommended,
            filename,
        }
    }

    fn scale_variant(
        base_name: &'static str,
        width: u32,
        height: u32,
        scale: ScaleFactor,
        category: AssetCategory,
        padding_recommended: bool,
    ) -> Self {
        let mut t = Self::new(
            base_name,
            width,
            height,
            scale.suffix().to_string(),
            category,
            padding_recommended,
        );
        t.scale = Some(scale);
        t
    }

    /// The recommended default padding (top = bottom = height/4) if padding is recommended.
    pub fn recommended_padding(&self) -> (u32, u32) {
        if self.padding_recommended {
            let p = self.height / 4;
            (p, p)
        } else {
            (0, 0)
        }
    }

    /// Clamp the given padding so it does not exceed half the image height.
    pub fn clamp_padding(&self, top: u32, bottom: u32) -> (u32, u32) {
        let max_pad = self.height / 2;
        (top.min(max_pad), bottom.min(max_pad))
    }

    /// The target width after subtracting 20% (the resize target width the source fits into).
    pub fn content_width(&self) -> u32 {
        self.width - self.width / 5
    }

    /// The content height available after subtracting padding.
    pub fn content_height(&self, top_padding: u32, bottom_padding: u32) -> u32 {
        self.height - top_padding - bottom_padding
    }
}

/// Returns all 51 asset templates matching the original UWP Visual Asset Generator.
pub fn all_templates() -> Vec<AssetTemplate> {
    let mut list = Vec::new();

    // ── Small Tile ──
    for (w, h, s) in [
        (71, 71, ScaleFactor::Scale100),
        (89, 89, ScaleFactor::Scale125),
        (107, 107, ScaleFactor::Scale150),
        (142, 142, ScaleFactor::Scale200),
        (284, 284, ScaleFactor::Scale400),
    ] {
        list.push(AssetTemplate::scale_variant(
            "SmallTile", w, h, s, AssetCategory::SmallTile, true,
        ));
    }

    // ── Medium Tile ──
    for (w, h, s) in [
        (150, 150, ScaleFactor::Scale100),
        (188, 188, ScaleFactor::Scale125),
        (225, 225, ScaleFactor::Scale150),
        (300, 300, ScaleFactor::Scale200),
        (600, 600, ScaleFactor::Scale400),
    ] {
        list.push(AssetTemplate::scale_variant(
            "Square150x150Logo", w, h, s, AssetCategory::MediumTile, true,
        ));
    }

    // ── Wide Tile ──
    for (w, h, s) in [
        (310, 150, ScaleFactor::Scale100),
        (388, 188, ScaleFactor::Scale125),
        (465, 225, ScaleFactor::Scale150),
        (620, 300, ScaleFactor::Scale200),
        (1240, 600, ScaleFactor::Scale400),
    ] {
        list.push(AssetTemplate::scale_variant(
            "Wide310x150Logo", w, h, s, AssetCategory::WideTile, true,
        ));
    }

    // ── Large Tile ──
    for (w, h, s) in [
        (310, 310, ScaleFactor::Scale100),
        (388, 388, ScaleFactor::Scale125),
        (465, 465, ScaleFactor::Scale150),
        (620, 620, ScaleFactor::Scale200),
        (1240, 1240, ScaleFactor::Scale400),
    ] {
        list.push(AssetTemplate::scale_variant(
            "LargeTile", w, h, s, AssetCategory::LargeTile, true,
        ));
    }

    // ── Splash Screen ──
    for (w, h, s) in [
        (620, 300, ScaleFactor::Scale100),
        (775, 375, ScaleFactor::Scale125),
        (930, 450, ScaleFactor::Scale150),
        (1240, 600, ScaleFactor::Scale200),
        (2480, 1200, ScaleFactor::Scale400),
    ] {
        list.push(AssetTemplate::scale_variant(
            "SplashScreen", w, h, s, AssetCategory::SplashScreen, true,
        ));
    }

    // ── Package Logo ──
    for (w, h, s) in [
        (50, 50, ScaleFactor::Scale100),
        (63, 63, ScaleFactor::Scale125),
        (75, 75, ScaleFactor::Scale150),
        (100, 100, ScaleFactor::Scale200),
        (200, 200, ScaleFactor::Scale400),
    ] {
        list.push(AssetTemplate::scale_variant(
            "StoreLogo", w, h, s, AssetCategory::PackageLogo, false,
        ));
    }

    // ── App Icon ──
    // scale variants
    for (w, h, s) in [
        (44, 44, ScaleFactor::Scale100),
        (55, 55, ScaleFactor::Scale125),
        (66, 66, ScaleFactor::Scale150),
        (88, 88, ScaleFactor::Scale200),
        (176, 176, ScaleFactor::Scale400),
    ] {
        list.push(AssetTemplate::scale_variant(
            "Square44x44Logo", w, h, s, AssetCategory::AppIcon, false,
        ));
    }

    // targetsize variants
    for &ts in &[16u32, 24, 32, 48, 256] {
        list.push(AssetTemplate::new(
            "Square44x44Logo", ts, ts,
            format!("targetsize-{}", ts),
            AssetCategory::AppIcon, false,
        ));
    }

    // targetsize-24_altform-unplated
    list.push(AssetTemplate::new(
        "Square44x44Logo", 24, 24,
        "targetsize-24_altform-unplated".into(),
        AssetCategory::AppIcon, false,
    ));

    // altform-unplated_targetsize variants
    for &ts in &[16u32, 24, 32, 48, 256] {
        list.push(AssetTemplate::new(
            "Square44x44Logo", ts, ts,
            format!("altform-unplated_targetsize-{}", ts),
            AssetCategory::AppIcon, false,
        ));
    }

    // altform-lightunplated_targetsize variants
    for &ts in &[16u32, 24, 32, 48, 256] {
        list.push(AssetTemplate::new(
            "Square44x44Logo", ts, ts,
            format!("altform-lightunplated_targetsize-{}", ts),
            AssetCategory::AppIcon, false,
        ));
    }

    list
}

/// Return templates filtered to a specific category.
pub fn templates_for_category(category: AssetCategory) -> Vec<AssetTemplate> {
    all_templates()
        .into_iter()
        .filter(|t| t.category == category)
        .collect()
}
