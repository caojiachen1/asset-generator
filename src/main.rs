mod cli;

use clap::Parser;
use cli::{Cli, Commands};
use asset_generator::{
    assets::{all_templates, templates_for_category, AssetCategory},
    pipeline,
    GeneratorError, AssetGenerator,
};

fn main() -> Result<(), GeneratorError> {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::List) => {
            println!("Asset categories:");
            for cat in AssetCategory::all() {
                let count = templates_for_category(*cat).len();
                println!("  {:20} — {} templates", cat.display_name(), count);
            }
            println!("\nTotal: {} templates across all categories", all_templates().len());
            return Ok(());
        }
        Some(Commands::Templates { category }) => {
            let cat: AssetCategory = (*category).into();
            println!("{} templates:", cat.display_name());
            for t in templates_for_category(cat) {
                println!(
                    "  {:50} {:>5}x{:<5} pad={}",
                    t.filename,
                    t.width,
                    t.height,
                    if t.padding_recommended {
                        "yes"
                    } else {
                        "no"
                    }
                );
            }
            return Ok(());
        }
        None => {
            let input = match &cli.input {
                Some(p) => p,
                None => {
                    eprintln!("Error: --input <INPUT> is required for asset generation");
                    std::process::exit(1);
                }
            };

            // Generate assets
            let categories: Vec<AssetCategory> =
                cli.category.iter().map(|c| AssetCategory::from(*c)).collect();

            let mut generator =
                AssetGenerator::new(input).map_err(|e| {
                    eprintln!("Error: {}", e);
                    e
                })?;

            generator = generator.with_output_dir(&cli.output);

            // Background
            if let Err(e) = pipeline::parse_hex_color(&cli.background) {
                eprintln!("Invalid background color '{}': {}", cli.background, e);
                std::process::exit(1);
            }
            generator = generator.with_background_hex(&cli.background);

            // Advanced options
            generator = generator
                .with_resampler(cli.resampler.into())
                .with_blend_mode(cli.blend.into())
                .with_alpha_mode(cli.alpha.into())
                .with_compression(cli.compression.into());

            // Padding
            if let (Some(t), Some(b)) = (cli.top_padding, cli.bottom_padding) {
                generator = generator.with_padding(t, b);
            }

            if !categories.is_empty() {
                generator = generator.with_categories(categories);
            }

            match generator.generate_all() {
                Ok(paths) => {
                    for p in &paths {
                        println!("  ✓ {}", p.display());
                    }
                    println!("\nGenerated {} assets in {}", paths.len(), cli.output);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    return Err(e);
                }
            }
        }
    }

    Ok(())
}
