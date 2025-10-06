use pixelate_r::image::types::Image;
use ndarray::Array3;

/// Create a gradient test image
fn create_gradient(width: usize, height: usize, channels: usize) -> Image {
    let mut data = Array3::<u8>::zeros((height, width, channels));
    for y in 0..height {
        for x in 0..width {
            data[[y, x, 0]] = ((x as f64 / width as f64) * 255.0) as u8; // Red gradient horizontal
            data[[y, x, 1]] = ((y as f64 / height as f64) * 255.0) as u8; // Green gradient vertical
            if channels > 2 {
                data[[y, x, 2]] = 128; // Blue constant
            }
        }
    }
    Image { width, height, channels, data }
}

/// Create solid color image
fn create_solid_color(width: usize, height: usize, color: &[u8], channels: usize) -> Image {
    let mut data = Array3::<u8>::zeros((height, width, channels));
    for c in 0..channels.min(color.len()) {
        data.slice_mut(ndarray::s![.., .., c]).fill(color[c]);
    }
    Image { width, height, channels, data }
}

/// Create checkerboard pattern
fn create_checkerboard(width: usize, height: usize, square_size: usize, channels: usize) -> Image {
    let mut data = Array3::<u8>::zeros((height, width, channels));
    for y in 0..height {
        for x in 0..width {
            if ((x / square_size) + (y / square_size)) % 2 == 0 {
                for c in 0..channels {
                    data[[y, x, c]] = 255;
                }
            }
        }
    }
    Image { width, height, channels, data }
}

/// Create RGBA gradient with alpha channel
fn create_rgba_gradient(width: usize, height: usize) -> Image {
    let mut data = Array3::<u8>::zeros((height, width, 4));
    for y in 0..height {
        for x in 0..width {
            data[[y, x, 0]] = ((x as f64 / width as f64) * 255.0) as u8;
            data[[y, x, 1]] = ((y as f64 / height as f64) * 255.0) as u8;
            data[[y, x, 2]] = 128;
            data[[y, x, 3]] = ((x as f64 / width as f64) * 255.0) as u8; // Alpha gradient
        }
    }
    Image { width, height, channels: 4, data }
}

#[test]
fn create_all_fixtures() {
    use std::path::Path;
    use std::fs;

    let fixtures_dir = "tests/integration/fixtures";
    fs::create_dir_all(fixtures_dir).unwrap();

    println!("Creating test fixtures...");

    // 1. Small gradient (32x32)
    let img = create_gradient(32, 32, 3);
    img.save(Path::new(&format!("{}/gradient_32x32.png", fixtures_dir))).unwrap();
    println!("✓ gradient_32x32.png");

    // 2. Medium gradient (64x64)
    let img = create_gradient(64, 64, 3);
    img.save(Path::new(&format!("{}/gradient_64x64.png", fixtures_dir))).unwrap();
    println!("✓ gradient_64x64.png");

    // 3. Solid red
    let img = create_solid_color(32, 32, &[255, 0, 0], 3);
    img.save(Path::new(&format!("{}/solid_red_32x32.png", fixtures_dir))).unwrap();
    println!("✓ solid_red_32x32.png");

    // 4. Checkerboard
    let img = create_checkerboard(64, 64, 8, 3);
    img.save(Path::new(&format!("{}/checkerboard_64x64.png", fixtures_dir))).unwrap();
    println!("✓ checkerboard_64x64.png");

    // 5. RGBA with alpha
    let img = create_rgba_gradient(32, 32);
    img.save(Path::new(&format!("{}/rgba_gradient_32x32.png", fixtures_dir))).unwrap();
    println!("✓ rgba_gradient_32x32.png");

    // 6. Larger test image (128x128)
    let img = create_gradient(128, 128, 3);
    img.save(Path::new(&format!("{}/gradient_128x128.png", fixtures_dir))).unwrap();
    println!("✓ gradient_128x128.png");

    println!("\nCreated 6 test fixtures in {}/", fixtures_dir);
}
