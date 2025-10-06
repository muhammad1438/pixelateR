/// Regression tests - save and compare against known good outputs
///
/// These tests ensure that changes to the codebase don't inadvertently
/// change the output for a given set of parameters.

use pixelate_r::image::types::Image;
use pixelate_r::Pyx;
use pixelate_r::palette::{Palette, predefined::PredefinedPalette};
use pixelate_r::dithering::DitherMode;
use std::path::Path;
use std::fs;

const GOLDEN_DIR: &str = "tests/integration/golden";

/// Helper to calculate if two images are identical
fn images_identical(img1: &Image, img2: &Image) -> bool {
    if img1.width != img2.width || img1.height != img2.height || img1.channels != img2.channels {
        return false;
    }

    for y in 0..img1.height {
        for x in 0..img1.width {
            for c in 0..img1.channels {
                if img1.data[[y, x, c]] != img2.data[[y, x, c]] {
                    return false;
                }
            }
        }
    }

    true
}

#[test]
#[ignore] // Run with: cargo test --test regression_tests -- --ignored
fn generate_golden_outputs() {
    // This test generates golden outputs for regression testing
    // Run once to create baseline, then use compare tests

    fs::create_dir_all(GOLDEN_DIR).unwrap();
    println!("Generating golden outputs in {}...", GOLDEN_DIR);

    // Test case 1: Gradient with Pico8, no dither
    let input = Image::load(Path::new("tests/integration/fixtures/gradient_32x32.png")).unwrap();
    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(PredefinedPalette::Pico8))
        .with_dither(DitherMode::None)
        .with_factor(2);
    pyx.config.depth = 1;

    let output = pyx.fit_transform(&input).unwrap();
    output.save(Path::new(&format!("{}/gradient_32x32_pico8_none.png", GOLDEN_DIR))).unwrap();
    println!("✓ gradient_32x32_pico8_none.png");

    // Test case 2: Gradient with GameBoy, no dither
    let input = Image::load(Path::new("tests/integration/fixtures/gradient_64x64.png")).unwrap();
    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(PredefinedPalette::GameBoyOriginal))
        .with_dither(DitherMode::None)
        .with_factor(2);
    pyx.config.depth = 1;

    let output = pyx.fit_transform(&input).unwrap();
    output.save(Path::new(&format!("{}/gradient_64x64_gameboy_none.png", GOLDEN_DIR))).unwrap();
    println!("✓ gradient_64x64_gameboy_none.png");

    // Test case 3: Checkerboard with Pico8, no dither
    let input = Image::load(Path::new("tests/integration/fixtures/checkerboard_64x64.png")).unwrap();
    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(PredefinedPalette::Pico8))
        .with_dither(DitherMode::None)
        .with_factor(2);
    pyx.config.depth = 1;

    let output = pyx.fit_transform(&input).unwrap();
    output.save(Path::new(&format!("{}/checkerboard_64x64_pico8_none.png", GOLDEN_DIR))).unwrap();
    println!("✓ checkerboard_64x64_pico8_none.png");

    // Test case 4: Gradient with Pico8, Bayer dither
    let input = Image::load(Path::new("tests/integration/fixtures/gradient_64x64.png")).unwrap();
    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(PredefinedPalette::Pico8))
        .with_dither(DitherMode::Bayer)
        .with_factor(2);
    pyx.config.depth = 1;

    let output = pyx.fit_transform(&input).unwrap();
    output.save(Path::new(&format!("{}/gradient_64x64_pico8_bayer.png", GOLDEN_DIR))).unwrap();
    println!("✓ gradient_64x64_pico8_bayer.png");

    // Test case 5: Gradient with Pico8, Floyd-Steinberg dither
    let input = Image::load(Path::new("tests/integration/fixtures/gradient_64x64.png")).unwrap();
    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(PredefinedPalette::Pico8))
        .with_dither(DitherMode::Floyd)
        .with_factor(2);
    pyx.config.depth = 1;

    let output = pyx.fit_transform(&input).unwrap();
    output.save(Path::new(&format!("{}/gradient_64x64_pico8_floyd.png", GOLDEN_DIR))).unwrap();
    println!("✓ gradient_64x64_pico8_floyd.png");

    println!("\nGolden outputs generated in {}/", GOLDEN_DIR);
}

#[test]
fn regression_gradient_pico8_none() {
    // Compare against saved golden output
    let golden_path = format!("{}/gradient_32x32_pico8_none.png", GOLDEN_DIR);

    if !Path::new(&golden_path).exists() {
        println!("Golden output not found. Run: cargo test --test regression_tests generate_golden_outputs -- --ignored");
        return;
    }

    let golden = Image::load(Path::new(&golden_path)).unwrap();

    let input = Image::load(Path::new("tests/integration/fixtures/gradient_32x32.png")).unwrap();
    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(PredefinedPalette::Pico8))
        .with_dither(DitherMode::None)
        .with_factor(2);
    pyx.config.depth = 1;

    let output = pyx.fit_transform(&input).unwrap();

    assert!(images_identical(&output, &golden),
        "Regression: output differs from golden for gradient_32x32_pico8_none");
}

#[test]
fn regression_gradient_gameboy_none() {
    let golden_path = format!("{}/gradient_64x64_gameboy_none.png", GOLDEN_DIR);

    if !Path::new(&golden_path).exists() {
        return;
    }

    let golden = Image::load(Path::new(&golden_path)).unwrap();

    let input = Image::load(Path::new("tests/integration/fixtures/gradient_64x64.png")).unwrap();
    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(PredefinedPalette::GameBoyOriginal))
        .with_dither(DitherMode::None)
        .with_factor(2);
    pyx.config.depth = 1;

    let output = pyx.fit_transform(&input).unwrap();

    assert!(images_identical(&output, &golden),
        "Regression: output differs from golden for gradient_64x64_gameboy_none");
}

#[test]
fn regression_checkerboard_pico8_none() {
    let golden_path = format!("{}/checkerboard_64x64_pico8_none.png", GOLDEN_DIR);

    if !Path::new(&golden_path).exists() {
        return;
    }

    let golden = Image::load(Path::new(&golden_path)).unwrap();

    let input = Image::load(Path::new("tests/integration/fixtures/checkerboard_64x64.png")).unwrap();
    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(PredefinedPalette::Pico8))
        .with_dither(DitherMode::None)
        .with_factor(2);
    pyx.config.depth = 1;

    let output = pyx.fit_transform(&input).unwrap();

    assert!(images_identical(&output, &golden),
        "Regression: output differs from golden for checkerboard_64x64_pico8_none");
}
