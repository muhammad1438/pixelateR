use pixelate_r::{Pyx, image::types::Image, palette::{Palette, predefined::PredefinedPalette}};

#[test]
fn pipeline_basic_transform() {
    // Create a simple test image
    let mut img = Image::new(4, 4, 3);

    // Set some pixel values
    for y in 0..4 {
        for x in 0..4 {
            img.data[[y, x, 0]] = (y * 64) as u8; // R
            img.data[[y, x, 1]] = (x * 64) as u8; // G
            img.data[[y, x, 2]] = 128; // B
        }
    }

    // Create Pyx with fixed palette and simple config
    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(PredefinedPalette::MonoBW))
        .with_factor(2); // Downscale by factor of 2

    // Test the pipeline
    let result = pyx.fit_transform(&img).unwrap();

    // Verify output dimensions
    assert_eq!(result.width, 2); // 4/2 = 2
    assert_eq!(result.height, 2); // 4/2 = 2
    assert_eq!(result.channels, 3);

    // Verify that quantization happened (should be black/white only)
    for y in 0..result.height {
        for x in 0..result.width {
            let r = result.data[[y, x, 0]];
            let g = result.data[[y, x, 1]];
            let b = result.data[[y, x, 2]];

            // MonoBW palette should result in pure black (0,0,0) or white (255,255,255)
            assert!(
                (r == 0 && g == 0 && b == 0) || (r == 255 && g == 255 && b == 255),
                "Pixel at ({}, {}) = ({}, {}, {}) not quantized to MonoBW", x, y, r, g, b
            );
        }
    }
}

#[test]
fn pipeline_with_upscale() {
    // Create a small test image
    let mut img = Image::new(2, 2, 3);

    // Set pixel values
    img.data[[0, 0, 0]] = 255; // White pixel
    img.data[[0, 0, 1]] = 255;
    img.data[[0, 0, 2]] = 255;

    // Create Pyx with upscaling
    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(PredefinedPalette::MonoBW));

    pyx.config.upscale = (2, 2); // 2x upscale

    // Test the pipeline
    let result = pyx.fit_transform(&img).unwrap();

    // Verify upscaled dimensions (2x2 -> 4x4)
    assert_eq!(result.width, 4);
    assert_eq!(result.height, 4);
    assert_eq!(result.channels, 3);
}

#[test]
fn pipeline_no_resize() {
    // Test that pipeline works without resizing
    let img = Image::new(6, 6, 3); // Larger image to survive downsampling

    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(PredefinedPalette::Pico8));

    pyx.config.depth = 0; // No downsampling iterations

    let result = pyx.fit_transform(&img).unwrap();

    // Should maintain original size when no resize config and no downsampling
    assert_eq!(result.width, 6);
    assert_eq!(result.height, 6);
    assert_eq!(result.channels, 3);
}