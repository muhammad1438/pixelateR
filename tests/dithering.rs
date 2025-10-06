use pixelate_r::{Pyx, image::types::Image, palette::Palette, dithering::DitherMode};

#[test]
fn pipeline_with_no_dither() {
    // Create a simple gradient image
    let mut img = Image::new(4, 4, 3);
    for y in 0..4 {
        for x in 0..4 {
            let value = ((x + y) * 32) as u8;
            img.data[[y, x, 0]] = value;
            img.data[[y, x, 1]] = value;
            img.data[[y, x, 2]] = value;
        }
    }

    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW))
        .with_dither(DitherMode::None);

    pyx.config.depth = 0; // No downsampling

    let result = pyx.fit_transform(&img).unwrap();

    // With no dithering and MonoBW palette, should get clear black/white separation
    assert_eq!(result.width, 4);
    assert_eq!(result.height, 4);

    // Verify all pixels are either pure black or pure white
    for y in 0..result.height {
        for x in 0..result.width {
            let r = result.data[[y, x, 0]];
            let g = result.data[[y, x, 1]];
            let b = result.data[[y, x, 2]];

            assert!(
                (r == 0 && g == 0 && b == 0) || (r == 255 && g == 255 && b == 255),
                "Pixel at ({}, {}) = ({}, {}, {}) not pure black or white", x, y, r, g, b
            );
        }
    }
}

#[test]
fn pipeline_with_naive_dither() {
    // Create a gradient image
    let mut img = Image::new(6, 6, 3);
    for y in 0..6 {
        for x in 0..6 {
            let value = ((x + y) * 21) as u8;
            img.data[[y, x, 0]] = value;
            img.data[[y, x, 1]] = value;
            img.data[[y, x, 2]] = value;
        }
    }

    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW))
        .with_dither(DitherMode::Naive);

    pyx.config.depth = 0; // No downsampling

    let result = pyx.fit_transform(&img).unwrap();

    // With naive dithering, should still get only black/white but with probabilistic distribution
    assert_eq!(result.width, 6);
    assert_eq!(result.height, 6);

    let mut black_count = 0;
    let mut white_count = 0;

    for y in 0..result.height {
        for x in 0..result.width {
            let r = result.data[[y, x, 0]];
            let g = result.data[[y, x, 1]];
            let b = result.data[[y, x, 2]];

            assert!(
                (r == 0 && g == 0 && b == 0) || (r == 255 && g == 255 && b == 255),
                "Pixel at ({}, {}) = ({}, {}, {}) not pure black or white", x, y, r, g, b
            );

            if r == 0 {
                black_count += 1;
            } else {
                white_count += 1;
            }
        }
    }

    // With gradient, should have both black and white pixels
    assert!(black_count > 0, "No black pixels in dithered gradient");
    assert!(white_count > 0, "No white pixels in dithered gradient");
}

#[test]
fn dither_mode_comparison() {
    // Same image, different dither modes should produce different results
    let mut img = Image::new(4, 4, 3);
    for y in 0..4 {
        for x in 0..4 {
            let value = 128; // Middle gray
            img.data[[y, x, 0]] = value;
            img.data[[y, x, 1]] = value;
            img.data[[y, x, 2]] = value;
        }
    }

    // No dither
    let mut pyx_none = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW))
        .with_dither(DitherMode::None);
    pyx_none.config.depth = 0;

    let result_none = pyx_none.fit_transform(&img).unwrap();

    // Naive dither
    let mut pyx_naive = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW))
        .with_dither(DitherMode::Naive);
    pyx_naive.config.depth = 0;

    let result_naive = pyx_naive.fit_transform(&img).unwrap();

    // Both should produce valid MonoBW images
    assert_eq!(result_none.width, 4);
    assert_eq!(result_naive.width, 4);

    // With middle gray, no dithering should pick one color consistently
    let first_pixel_none = result_none.data[[0, 0, 0]];
    let mut all_same_none = true;
    for y in 0..4 {
        for x in 0..4 {
            if result_none.data[[y, x, 0]] != first_pixel_none {
                all_same_none = false;
                break;
            }
        }
    }

    // Naive dithering with middle gray might produce varied results
    let first_pixel_naive = result_naive.data[[0, 0, 0]];
    let mut all_same_naive = true;
    for y in 0..4 {
        for x in 0..4 {
            if result_naive.data[[y, x, 0]] != first_pixel_naive {
                all_same_naive = false;
                break;
            }
        }
    }

    // No dither should be consistent
    assert!(all_same_none, "No dithering should produce uniform output for uniform input");

    // Note: Naive dithering may or may not be uniform depending on randomness
    // We just verify it produces valid output
}

#[test]
fn dither_with_auto_palette() {
    // Test dithering with auto-generated palette
    let mut img = Image::new(4, 4, 3);
    // Create two regions
    for y in 0..2 {
        for x in 0..4 {
            img.data[[y, x, 0]] = 200;
            img.data[[y, x, 1]] = 50;
            img.data[[y, x, 2]] = 50;
        }
    }
    for y in 2..4 {
        for x in 0..4 {
            img.data[[y, x, 0]] = 50;
            img.data[[y, x, 1]] = 50;
            img.data[[y, x, 2]] = 200;
        }
    }

    let mut pyx = Pyx::new()
        .with_palette(Palette::AutoGenerated(2))
        .with_dither(DitherMode::Naive);

    pyx.config.depth = 0;

    let result = pyx.fit_transform(&img).unwrap();

    assert_eq!(result.width, 4);
    assert_eq!(result.height, 4);

    // Should have learned red and blue colors and dithered appropriately
    // Just verify it completes without errors
}

#[test]
fn pipeline_with_bayer_dither() {
    let mut img = Image::new(8, 8, 3);
    for y in 0..8 {
        for x in 0..8 {
            let value = ((x + y) * 16) as u8;
            img.data[[y, x, 0]] = value;
            img.data[[y, x, 1]] = value;
            img.data[[y, x, 2]] = value;
        }
    }

    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW))
        .with_dither(DitherMode::Bayer);

    pyx.config.depth = 0;

    let result = pyx.fit_transform(&img).unwrap();

    assert_eq!(result.width, 8);
    assert_eq!(result.height, 8);

    // Verify all pixels are quantized to palette
    for y in 0..result.height {
        for x in 0..result.width {
            let r = result.data[[y, x, 0]];
            assert!(r == 0 || r == 255, "Bayer dithering should quantize to palette");
        }
    }
}

#[test]
fn pipeline_with_floyd_steinberg_dither() {
    let mut img = Image::new(8, 8, 3);
    for y in 0..8 {
        for x in 0..8 {
            let value = (x * 32) as u8;
            img.data[[y, x, 0]] = value;
            img.data[[y, x, 1]] = value;
            img.data[[y, x, 2]] = value;
        }
    }

    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW))
        .with_dither(DitherMode::Floyd);

    pyx.config.depth = 0;

    let result = pyx.fit_transform(&img).unwrap();

    assert_eq!(result.width, 8);
    assert_eq!(result.height, 8);

    // Verify all pixels are quantized
    for y in 0..result.height {
        for x in 0..result.width {
            let r = result.data[[y, x, 0]];
            assert!(r == 0 || r == 255, "Floyd-Steinberg should quantize to palette");
        }
    }

    // Floyd-Steinberg on gradient should produce varied pattern
    let mut has_black = false;
    let mut has_white = false;
    for y in 0..8 {
        for x in 0..8 {
            if result.data[[y, x, 0]] == 0 {
                has_black = true;
            } else {
                has_white = true;
            }
        }
    }
    assert!(has_black && has_white, "Should have both colors in gradient");
}

#[test]
fn pipeline_with_atkinson_dither() {
    let mut img = Image::new(8, 8, 3);
    for y in 0..8 {
        for x in 0..8 {
            let value = (x * 32) as u8;
            img.data[[y, x, 0]] = value;
            img.data[[y, x, 1]] = value;
            img.data[[y, x, 2]] = value;
        }
    }

    let mut pyx = Pyx::new()
        .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW))
        .with_dither(DitherMode::Atkinson);

    pyx.config.depth = 0;

    let result = pyx.fit_transform(&img).unwrap();

    assert_eq!(result.width, 8);
    assert_eq!(result.height, 8);

    // Verify all pixels are quantized
    for y in 0..result.height {
        for x in 0..result.width {
            let r = result.data[[y, x, 0]];
            assert!(r == 0 || r == 255, "Atkinson should quantize to palette");
        }
    }
}

#[test]
fn all_dither_modes_produce_valid_output() {
    let mut img = Image::new(4, 4, 3);
    for y in 0..4 {
        for x in 0..4 {
            img.data[[y, x, 0]] = 128;
            img.data[[y, x, 1]] = 128;
            img.data[[y, x, 2]] = 128;
        }
    }

    let modes = vec![
        DitherMode::None,
        DitherMode::Naive,
        DitherMode::Bayer,
        DitherMode::Floyd,
        DitherMode::Atkinson,
    ];

    for mode in modes {
        let mut pyx = Pyx::new()
            .with_palette(Palette::Predefined(pixelate_r::palette::predefined::PredefinedPalette::MonoBW))
            .with_dither(mode);

        pyx.config.depth = 0;

        let result = pyx.fit_transform(&img);
        assert!(result.is_ok(), "Dither mode {:?} should work", mode);

        let result = result.unwrap();
        assert_eq!(result.width, 4);
        assert_eq!(result.height, 4);
    }
}