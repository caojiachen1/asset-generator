# Asset Generator

Generate 51 multi-resolution PNG assets (tiles, icons, splash screens) from a single source image. Library + CLI.

## Quick Start

```bash
# Generate all assets
asset-gen -i logo.png -o ./output

# Only app icons with a red background
asset-gen -i logo.png -o ./icons --category app-icon -b "#FF0000"

# List what's available
asset-gen list
asset-gen templates small-tile
```

## Source Image Requirements

| Property | Recommendation |
|---|---|
| **Format** | PNG with alpha transparency |
| **Resolution** | ≥ 1024×1024 px (2048+ ideal) |
| **Aspect ratio** | Square or near-square works best |
| **Content** | Leave breathing room — padding is auto-applied (25% tiles, 0% icons) |

The largest output is SplashScreen scale-400 (2480×1200), so larger sources produce sharper results.

## Library Usage

```rust
use asset_generator::AssetGenerator;

let files = AssetGenerator::new("logo.png")
    .unwrap()
    .with_output_dir("output")
    .with_background_hex("#00000000")
    .generate_all()
    .unwrap();
```

## CLI Options

```
-i, --input <PATH>        Source PNG
-o, --output <DIR>        Output directory [default: assets]
-b, --background <HEX>    Background #RRGGBB or #RRGGBBAA [default: 00000000]
--resampler <FILTER>      nearest, triangle, catmull-rom, gaussian, lanczos3
--blend <MODE>            normal, multiply, screen, overlay, add, darken, lighten
--alpha <MODE>            src-over, src, src-out, dest-over, dest-atop, xor
--compression <LEVEL>     none, fast, default, best
--top-padding <PX>        Override recommended top padding
--bottom-padding <PX>     Override recommended bottom padding
--category <CAT>          Filter to one category (repeatable)
```

## Asset Categories (51 files total)

| Category | Files | Sizes (scale-100) |
|---|---|---|
| Small Tile | 5 | 71×71 – 284×284 |
| Medium Tile | 5 | 150×150 – 600×600 |
| Wide Tile | 5 | 310×150 – 1240×600 |
| Large Tile | 5 | 310×310 – 1240×1240 |
| App Icon | 21 | 16×16 – 256×256 |
| Splash Screen | 5 | 620×300 – 2480×1200 |
| Package Logo | 5 | 50×50 – 200×200 |

## Build

```bash
cargo build --release
```
