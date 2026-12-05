#[cfg(not(target_family = "wasm"))]
use std::path::Path;

use image::ImageEncoder;

use crate::color::Color;
use crate::{msg, Result};

/// A CPU-side RGBA8 image.
///
/// Useful for generating textures, reading pixels or exporting screenshots.
#[derive(Clone, Debug)]
pub struct Image {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Image {
    pub fn new(width: u32, height: u32, color: Color) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        let mut pixels = Vec::with_capacity((width * height * 4) as usize);
        let rgba = color.to_rgba8();
        for _ in 0..width * height {
            pixels.extend_from_slice(&rgba);
        }
        Self {
            width,
            height,
            pixels,
        }
    }

    pub fn from_rgba8(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self> {
        let width = width.max(1);
        let height = height.max(1);
        if pixels.len() != (width * height * 4) as usize {
            return Err(msg("image data must contain exactly width * height * 4 bytes"));
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = crate::path::resolve(path);
        Self::from_bytes(&std::fs::read(path)?)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let image = image::load_from_memory(bytes)?.to_rgba8();
        let (width, height) = image.dimensions();
        Ok(Self {
            width,
            height,
            pixels: image.into_raw(),
        })
    }

    #[inline]
    pub fn width(&self) -> u32 {
        self.width
    }

    #[inline]
    pub fn height(&self) -> u32 {
        self.height
    }

    #[inline]
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    #[inline]
    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height.max(1) as f32
    }

    #[inline]
    pub fn as_rgba8(&self) -> &[u8] {
        &self.pixels
    }

    #[inline]
    pub fn into_rgba8(self) -> Vec<u8> {
        self.pixels
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        if x >= self.width || y >= self.height {
            return Color::TRANSPARENT;
        }
        let i = ((y * self.width + x) * 4) as usize;
        Color::from_rgba8(
            self.pixels[i],
            self.pixels[i + 1],
            self.pixels[i + 2],
            self.pixels[i + 3],
        )
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }
        let i = ((y * self.width + x) * 4) as usize;
        self.pixels[i..i + 4].copy_from_slice(&color.to_rgba8());
    }

    pub fn fill(&mut self, color: Color) {
        let rgba = color.to_rgba8();
        for pixel in self.pixels.chunks_exact_mut(4) {
            pixel.copy_from_slice(&rgba);
        }
    }

    pub fn blit(&mut self, source: &Image, x: u32, y: u32) {
        for row in 0..source.height {
            let dst_y = y + row;
            if dst_y >= self.height || x >= self.width {
                break;
            }
            let copy_w = source.width.min(self.width - x);
            let src_start = (row * source.width * 4) as usize;
            let dst_start = ((dst_y * self.width + x) * 4) as usize;
            let len = (copy_w * 4) as usize;
            self.pixels[dst_start..dst_start + len]
                .copy_from_slice(&source.pixels[src_start..src_start + len]);
        }
    }

    pub fn flip_x(&mut self) {
        let stride = (self.width * 4) as usize;
        for row in self.pixels.chunks_exact_mut(stride) {
            for x in 0..self.width as usize / 2 {
                let a = x * 4;
                let b = (self.width as usize - 1 - x) * 4;
                for k in 0..4 {
                    row.swap(a + k, b + k);
                }
            }
        }
    }

    pub fn flip_y(&mut self) {
        let stride = (self.width * 4) as usize;
        let height = self.height as usize;
        for y in 0..height / 2 {
            let a = y * stride;
            let b = (height - 1 - y) * stride;
            for k in 0..stride {
                self.pixels.swap(a + k, b + k);
            }
        }
    }

    pub fn resize(&self, width: u32, height: u32) -> Result<Self> {
        let width = width.max(1);
        let height = height.max(1);
        let source = image::RgbaImage::from_raw(self.width, self.height, self.pixels.clone())
            .ok_or_else(|| msg("invalid image buffer"))?;
        let resized = image::imageops::resize(
            &source,
            width,
            height,
            image::imageops::FilterType::Triangle,
        );
        Ok(Self {
            width,
            height,
            pixels: resized.into_raw(),
        })
    }

    pub fn to_png(&self) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        let encoder = image::codecs::png::PngEncoder::new(&mut out);
        encoder.write_image(
            &self.pixels,
            self.width,
            self.height,
            image::ExtendedColorType::Rgba8,
        )?;
        Ok(out)
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn export_png(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = crate::path::resolve(path);
        std::fs::write(path, self.to_png()?)?;
        Ok(())
    }
}
