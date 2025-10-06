use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use pixelate_r::image::types::Image;
use pixelate_r::palette::{Palette, predefined::PredefinedPalette, custom::CustomPalette};
use pixelate_r::Pyx;
use pixelate_r::dithering::DitherMode;
use pixelate_r::processing::downsampling::SobelDownsampler;
use pixelate_r::processing::color_space::{rgb_to_hsv, hsv_to_rgb, rgb_to_lab};
use ndarray::Array3;
use std::path::Path;

fn create_test_image(size: usize) -> Image {
    let mut data = Array3::<u8>::zeros((size, size, 3));
    for y in 0..size {
        for x in 0..size {
            data[[y, x, 0]] = ((x as f64 / size as f64) * 255.0) as u8;
            data[[y, x, 1]] = ((y as f64 / size as f64) * 255.0) as u8;
            data[[y, x, 2]] = 128;
        }
    }
    Image { width: size, height: size, channels: 3, data }
}

fn benchmark_image_operations(c: &mut Criterion) {
    let img = create_test_image(256);

    c.bench_function("image_to_float", |b| {
        b.iter(|| {
            black_box(img.to_float())
        })
    });

    let float_img = img.to_float();
    c.bench_function("image_from_float", |b| {
        b.iter(|| {
            black_box(Image::from_float(&float_img))
        })
    });

    c.bench_function("image_resize_256_to_128", |b| {
        b.iter(|| {
            black_box(img.resize(128, 128))
        })
    });
}

fn benchmark_palette_operations(c: &mut Criterion) {
    c.bench_function("predefined_palette_colors", |b| {
        b.iter(|| {
            let palette = black_box(PredefinedPalette::Pico8);
            black_box(palette.colors())
        })
    });

    c.bench_function("custom_palette_from_hex", |b| {
        let hex_colors = ["#FF0000", "#00FF00", "#0000FF", "#FFFF00", "#FF00FF", "#00FFFF", "#FFFFFF", "#000000"];
        b.iter(|| {
            black_box(CustomPalette::from_hex(&hex_colors).unwrap())
        })
    });

    c.bench_function("custom_palette_from_rgb", |b| {
        let rgb_colors = [
            [255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0],
            [255, 0, 255], [0, 255, 255], [255, 255, 255], [0, 0, 0]
        ];
        b.iter(|| {
            black_box(CustomPalette::from_rgb(&rgb_colors))
        })
    });

    let palette = Palette::Predefined(PredefinedPalette::Pico8);
    c.bench_function("palette_colors_access", |b| {
        b.iter(|| {
            black_box(palette.colors())
        })
    });
}

fn benchmark_color_space_conversions(c: &mut Criterion) {
    let img = create_test_image(128);
    let float_img = img.to_float();

    c.bench_function("rgb_to_hsv_128x128", |b| {
        b.iter(|| {
            black_box(rgb_to_hsv(&float_img))
        })
    });

    let hsv_img = rgb_to_hsv(&float_img);
    c.bench_function("hsv_to_rgb_128x128", |b| {
        b.iter(|| {
            black_box(hsv_to_rgb(&hsv_img))
        })
    });

    c.bench_function("rgb_to_lab_128x128", |b| {
        b.iter(|| {
            black_box(rgb_to_lab(&float_img))
        })
    });
}

fn benchmark_downsampling(c: &mut Criterion) {
    let img = create_test_image(256);
    let float_img = img.to_float();

    let downsampler = SobelDownsampler::new(3);

    c.bench_function("sobel_downsample_256_depth1", |b| {
        b.iter(|| {
            black_box(downsampler.downsample(&float_img, 1))
        })
    });

    c.bench_function("sobel_downsample_256_depth2", |b| {
        b.iter(|| {
            black_box(downsampler.downsample(&float_img, 2))
        })
    });
}

fn benchmark_full_pipeline(c: &mut Criterion) {
    let mut group = c.benchmark_group("full_pipeline");

    for size in [64, 128, 256].iter() {
        let img = create_test_image(*size);

        group.bench_with_input(BenchmarkId::new("pico8_none", size), size, |b, _| {
            b.iter(|| {
                let mut pyx = Pyx::new()
                    .with_palette(Palette::Predefined(PredefinedPalette::Pico8))
                    .with_dither(DitherMode::None)
                    .with_factor(2);
                pyx.config.depth = 1;
                black_box(pyx.fit_transform(&img).unwrap())
            });
        });

        group.bench_with_input(BenchmarkId::new("pico8_bayer", size), size, |b, _| {
            b.iter(|| {
                let mut pyx = Pyx::new()
                    .with_palette(Palette::Predefined(PredefinedPalette::Pico8))
                    .with_dither(DitherMode::Bayer)
                    .with_factor(2);
                pyx.config.depth = 1;
                black_box(pyx.fit_transform(&img).unwrap())
            });
        });

        group.bench_with_input(BenchmarkId::new("pico8_floyd", size), size, |b, _| {
            b.iter(|| {
                let mut pyx = Pyx::new()
                    .with_palette(Palette::Predefined(PredefinedPalette::Pico8))
                    .with_dither(DitherMode::Floyd)
                    .with_factor(2);
                pyx.config.depth = 1;
                black_box(pyx.fit_transform(&img).unwrap())
            });
        });
    }

    group.finish();
}

fn benchmark_dithering_modes(c: &mut Criterion) {
    let mut group = c.benchmark_group("dithering");
    let img = create_test_image(128);

    for mode in [DitherMode::None, DitherMode::Naive, DitherMode::Bayer,
                 DitherMode::Floyd, DitherMode::Atkinson].iter() {
        let mode_name = format!("{:?}", mode);
        group.bench_with_input(BenchmarkId::new("128x128", &mode_name), mode, |b, mode| {
            b.iter(|| {
                let mut pyx = Pyx::new()
                    .with_palette(Palette::Predefined(PredefinedPalette::Pico8))
                    .with_dither(*mode)
                    .with_factor(2);
                pyx.config.depth = 1;
                black_box(pyx.fit_transform(&img).unwrap())
            });
        });
    }

    group.finish();
}

fn benchmark_kmeans(c: &mut Criterion) {
    use pixelate_r::ml::clustering::KMeans;
    use ndarray::Array2;

    let img = create_test_image(64);
    let float_img = img.to_float();
    let (h, w, _) = float_img.dim();

    // Flatten to 2D array (n_samples x 3)
    let mut pixel_data = Array2::<f64>::zeros((h * w, 3));
    let mut idx = 0;
    for y in 0..h {
        for x in 0..w {
            pixel_data[[idx, 0]] = float_img[[y, x, 0]];
            pixel_data[[idx, 1]] = float_img[[y, x, 1]];
            pixel_data[[idx, 2]] = float_img[[y, x, 2]];
            idx += 1;
        }
    }

    c.bench_function("kmeans_8colors_64x64", |b| {
        b.iter(|| {
            let mut kmeans = KMeans::new(8)
                .with_max_iter(50)
                .with_tolerance(1e-4);
            black_box(kmeans.fit(&pixel_data).unwrap())
        });
    });
}

criterion_group!(
    benches,
    benchmark_image_operations,
    benchmark_palette_operations,
    benchmark_color_space_conversions,
    benchmark_downsampling,
    benchmark_full_pipeline,
    benchmark_dithering_modes,
    benchmark_kmeans
);
criterion_main!(benches);