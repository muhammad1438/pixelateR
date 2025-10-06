use pixelate_r::{Pyx, image::types::Image, palette::Palette};

#[test]
fn pipeline_with_alpha_channel() {
    // Create RGBA image with transparency
    let mut img = Image::new(4, 4, 4);

    // Top half opaque, bottom half transparent
    for y in 0..2 {
        for x in 0..4 {
            img.data[[y, x, 0]] = 200; // Red
            img.data[[y, x, 1]] = 50;
            img.data[[y, x, 2]] = 50;
            img.data[[y, x, 3]] = 255; // Opaque
        }
    }

    for y in 2..4 {
        for x in 0..4 {
            img.data[[y, x, 0]] = 50; // Blue
            img.data[[y, x, 1]] = 50;
            img.data[[y, x, 2]] = 200;
            img.data[[y, x, 3]] = 50; // Transparent (below default 0.6 threshold)
        }
    }

    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW));

    pyx.config.depth = 0;

    let result = pyx.fit_transform(&img).unwrap();

    // Should process successfully
    assert_eq!(result.width, 4);
    assert_eq!(result.height, 4);
    assert_eq!(result.channels, 4); // Should preserve alpha channel

    // Transparent pixels should have been zeroed out
    for y in 2..4 {
        for x in 0..4 {
            assert_eq!(result.data[[y, x, 3]], 0, "Transparent pixels should have alpha=0");
        }
    }

    // Opaque pixels should have alpha=255
    for y in 0..2 {
        for x in 0..4 {
            assert_eq!(result.data[[y, x, 3]], 255, "Opaque pixels should have alpha=255");
        }
    }
}

#[test]
fn pipeline_without_alpha_channel() {
    // RGB image without alpha
    let mut img = Image::new(4, 4, 3);

    for y in 0..4 {
        for x in 0..4 {
            img.data[[y, x, 0]] = 128;
            img.data[[y, x, 1]] = 128;
            img.data[[y, x, 2]] = 128;
        }
    }

    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW));

    pyx.config.depth = 0;

    let result = pyx.fit_transform(&img).unwrap();

    // Should process successfully without alpha
    assert_eq!(result.width, 4);
    assert_eq!(result.height, 4);
    assert_eq!(result.channels, 3); // No alpha channel
}

#[test]
fn alpha_dilate_fills_transparent_regions() {
    // Test that transparent pixels get filled with colors from neighbors
    let mut img = Image::new(5, 5, 4);

    // Create opaque border, transparent center
    for y in 0..5 {
        for x in 0..5 {
            if y == 0 || y == 4 || x == 0 || x == 4 {
                // Opaque border - white
                img.data[[y, x, 0]] = 255;
                img.data[[y, x, 1]] = 255;
                img.data[[y, x, 2]] = 255;
                img.data[[y, x, 3]] = 255;
            } else {
                // Transparent center - black
                img.data[[y, x, 0]] = 0;
                img.data[[y, x, 1]] = 0;
                img.data[[y, x, 2]] = 0;
                img.data[[y, x, 3]] = 0;
            }
        }
    }

    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW));

    pyx.config.depth = 0;

    let result = pyx.fit_transform(&img).unwrap();

    // Center transparent pixels should have been filled with neighbor colors
    // and marked as transparent (alpha=0)
    assert_eq!(result.data[[2, 2, 3]], 0, "Center should be marked transparent");

    // RGB values should have been dilated from opaque neighbors
    // (Exact values depend on dilation, but should not be pure black anymore)
}

#[test]
fn alpha_threshold_customization() {
    // Test custom alpha threshold
    let mut img = Image::new(3, 3, 4);

    // Set all pixels to semi-transparent (alpha=128)
    for y in 0..3 {
        for x in 0..3 {
            img.data[[y, x, 0]] = 200;
            img.data[[y, x, 1]] = 100;
            img.data[[y, x, 2]] = 50;
            img.data[[y, x, 3]] = 128; // 50% transparent
        }
    }

    // With high threshold (0.9), all should be considered transparent
    let mut pyx_high = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW));

    pyx_high.config.alpha_threshold = 0.9;
    pyx_high.config.depth = 0;

    let result_high = pyx_high.fit_transform(&img).unwrap();

    // With threshold at 0.9, pixels with alpha=128/255=0.5 should be zeroed
    for y in 0..3 {
        for x in 0..3 {
            assert_eq!(result_high.data[[y, x, 3]], 0, "High threshold should zero out semi-transparent");
        }
    }

    // With low threshold (0.3), all should be considered opaque
    let mut pyx_low = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW));

    pyx_low.config.alpha_threshold = 0.3;
    pyx_low.config.depth = 0;

    let result_low = pyx_low.fit_transform(&img).unwrap();

    // With threshold at 0.3, pixels with alpha=128/255=0.5 should be kept opaque
    for y in 0..3 {
        for x in 0..3 {
            assert_eq!(result_low.data[[y, x, 3]], 255, "Low threshold should keep semi-transparent as opaque");
        }
    }
}

#[test]
fn rgba_with_auto_palette() {
    // Test alpha handling with auto-generated palette
    let mut img = Image::new(4, 4, 4);

    // Create two colored regions, both opaque
    for y in 0..2 {
        for x in 0..4 {
            img.data[[y, x, 0]] = 200;
            img.data[[y, x, 1]] = 50;
            img.data[[y, x, 2]] = 50;
            img.data[[y, x, 3]] = 255;
        }
    }

    for y in 2..4 {
        for x in 0..4 {
            img.data[[y, x, 0]] = 50;
            img.data[[y, x, 1]] = 50;
            img.data[[y, x, 2]] = 200;
            img.data[[y, x, 3]] = 255;
        }
    }

    let mut pyx = Pyx::new()
        .with_palette(Palette::AutoGenerated(2));

    pyx.config.depth = 0;

    let result = pyx.fit_transform(&img);
    assert!(result.is_ok(), "Should handle RGBA with auto-palette");

    let result = result.unwrap();
    assert_eq!(result.channels, 4);
}