//! Simple shelf-packing texture atlas.

use crate::color::Color;
use crate::image::Image;
use crate::math::Rect;
use crate::texture::{FilterMode, Texture2D};
use crate::{msg, Result};

pub struct AtlasBuilder {
    image: Image,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
    padding: u32,
}

impl AtlasBuilder {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            image: Image::new(width.max(1), height.max(1), Color::TRANSPARENT),
            cursor_x: 0,
            cursor_y: 0,
            row_height: 0,
            padding: 1,
        }
    }

    pub fn with_padding(mut self, padding: u32) -> Self {
        self.padding = padding;
        self
    }

    /// Adds an image and returns its pixel rect inside the atlas.
    pub fn add(&mut self, image: &Image) -> Option<Rect> {
        let (width, height) = self.image.size();
        let padded_w = image.width() + self.padding * 2;
        let padded_h = image.height() + self.padding * 2;
        if padded_w > width {
            return None;
        }
        if self.cursor_x + padded_w > width {
            self.cursor_x = 0;
            self.cursor_y += self.row_height;
            self.row_height = 0;
        }
        if self.cursor_y + padded_h > height {
            return None;
        }
        let x = self.cursor_x + self.padding;
        let y = self.cursor_y + self.padding;
        self.image.blit(image, x, y);
        self.cursor_x += padded_w;
        self.row_height = self.row_height.max(padded_h);
        Some(Rect::new(
            x as f32,
            y as f32,
            image.width() as f32,
            image.height() as f32,
        ))
    }

    pub fn size(&self) -> (u32, u32) {
        self.image.size()
    }

    /// Uploads the packed image as a texture. Must be called inside a frame.
    pub fn build(self) -> Result<TextureAtlas> {
        if self.cursor_x == 0 && self.cursor_y == 0 && self.row_height == 0 {
            return Err(msg("atlas is empty"));
        }
        let texture = crate::texture_from_image(&self.image);
        texture.set_filter(FilterMode::Nearest);
        Ok(TextureAtlas {
            texture,
            width: self.image.width(),
            height: self.image.height(),
        })
    }
}

#[derive(Clone)]
pub struct TextureAtlas {
    texture: Texture2D,
    width: u32,
    height: u32,
}

impl TextureAtlas {
    pub fn texture(&self) -> &Texture2D {
        &self.texture
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn draw(&self, region: Rect, x: f32, y: f32, color: Color) {
        crate::draw_texture_rect(&self.texture, Rect::new(x, y, region.w, region.h), region, color);
    }
}

impl std::fmt::Debug for TextureAtlas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextureAtlas")
            .field("width", &self.width)
            .field("height", &self.height)
            .finish()
    }
}
