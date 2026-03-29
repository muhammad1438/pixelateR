use ndarray::Array3;

#[derive(Debug, Clone)]
pub struct Image {
    pub data: Array3<u8>, // (H, W, C)
    pub width: usize,
    pub height: usize,
    pub channels: usize,
}

impl Image {
    pub fn new(width: usize, height: usize, channels: usize) -> Self {
        let data = Array3::<u8>::zeros((height, width, channels));
        Self {
            data,
            width,
            height,
            channels,
        }
    }

    pub fn from_raw(
        data: Vec<u8>,
        width: usize,
        height: usize,
        channels: usize,
    ) -> anyhow::Result<Self> {
        let expected = width * height * channels;
        anyhow::ensure!(data.len() == expected, "raw buffer size mismatch");
        let data = Array3::from_shape_vec((height, width, channels), data)?;
        Ok(Self {
            data,
            width,
            height,
            channels,
        })
    }

    pub fn to_float(&self) -> ndarray::Array3<f64> {
        self.data.map(|&v| (v as f64) / 255.0)
    }

    pub fn from_float(f: &ndarray::Array3<f64>) -> Self {
        let (h, w, c) = f.dim();
        let data = f.map(|&v| {
            let v = (v * 255.0).clamp(0.0, 255.0);
            v as u8
        });
        Self {
            data,
            width: w,
            height: h,
            channels: c,
        }
    }

    pub fn resize(&self, new_width: usize, new_height: usize) -> anyhow::Result<Self> {
        // Simple nearest-neighbor using image crate
        use image::{RgbImage, RgbaImage};
        if self.channels == 3 {
            let mut buf = RgbImage::new(self.width as u32, self.height as u32);
            for y in 0..self.height {
                for x in 0..self.width {
                    let p = self.data.slice(ndarray::s![y, x, ..]);
                    buf.put_pixel(x as u32, y as u32, image::Rgb([p[0], p[1], p[2]]));
                }
            }
            let resized = image::imageops::resize(
                &buf,
                new_width as u32,
                new_height as u32,
                image::imageops::FilterType::Nearest,
            );
            let mut out = Vec::with_capacity(new_width * new_height * 3);
            for pix in resized.pixels() {
                out.extend_from_slice(&pix.0);
            }
            Self::from_raw(out, new_width, new_height, 3)
        } else {
            let mut buf = RgbaImage::new(self.width as u32, self.height as u32);
            for y in 0..self.height {
                for x in 0..self.width {
                    let p = self.data.slice(ndarray::s![y, x, ..]);
                    buf.put_pixel(x as u32, y as u32, image::Rgba([p[0], p[1], p[2], p[3]]));
                }
            }
            let resized = image::imageops::resize(
                &buf,
                new_width as u32,
                new_height as u32,
                image::imageops::FilterType::Nearest,
            );
            let mut out = Vec::with_capacity(new_width * new_height * 4);
            for pix in resized.pixels() {
                out.extend_from_slice(&pix.0);
            }
            Self::from_raw(out, new_width, new_height, 4)
        }
    }

    pub fn has_alpha(&self) -> bool {
        self.channels == 4
    }

    /// Load image from file
    pub fn load(path: impl AsRef<std::path::Path>) -> anyhow::Result<Self> {
        super::utils::load(path.as_ref().to_str().unwrap())
    }

    /// Save image to file
    pub fn save(&self, path: impl AsRef<std::path::Path>) -> anyhow::Result<()> {
        super::utils::save(path.as_ref().to_str().unwrap(), self)
    }
}
