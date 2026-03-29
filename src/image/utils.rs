use anyhow::Result;
use image::GenericImageView;

use super::types::Image;

pub fn load(path: &str) -> Result<Image> {
    let dyn_img = image::open(path)?;
    let (w, h) = dyn_img.dimensions();
    // Preserve channels where possible; prefer RGB/RGBA outputs
    match dyn_img {
        image::DynamicImage::ImageRgb8(rgb) => {
            let mut out = Vec::with_capacity((w * h * 3) as usize);
            for p in rgb.pixels() {
                out.extend_from_slice(&p.0);
            }
            Image::from_raw(out, w as usize, h as usize, 3)
        }
        image::DynamicImage::ImageRgba8(rgba) => {
            let mut out = Vec::with_capacity((w * h * 4) as usize);
            for p in rgba.pixels() {
                out.extend_from_slice(&p.0);
            }
            Image::from_raw(out, w as usize, h as usize, 4)
        }
        _ => {
            // Fallback to RGBA
            let rgba = dyn_img.to_rgba8();
            let mut out = Vec::with_capacity((w * h * 4) as usize);
            for p in rgba.pixels() {
                out.extend_from_slice(&p.0);
            }
            Image::from_raw(out, w as usize, h as usize, 4)
        }
    }
}

pub fn save(path: &str, img: &Image) -> Result<()> {
    if img.channels == 3 {
        use image::{ImageBuffer, RgbImage};
        let mut buf: RgbImage = ImageBuffer::new(img.width as u32, img.height as u32);
        for y in 0..img.height {
            for x in 0..img.width {
                let p = img.data.slice(ndarray::s![y, x, ..]);
                buf.put_pixel(x as u32, y as u32, image::Rgb([p[0], p[1], p[2]]));
            }
        }
        buf.save(path)?;
    } else {
        use image::{ImageBuffer, RgbaImage};
        let mut buf: RgbaImage = ImageBuffer::new(img.width as u32, img.height as u32);
        for y in 0..img.height {
            for x in 0..img.width {
                let p = img.data.slice(ndarray::s![y, x, ..]);
                buf.put_pixel(x as u32, y as u32, image::Rgba([p[0], p[1], p[2], p[3]]));
            }
        }
        buf.save(path)?;
    }
    Ok(())
}
