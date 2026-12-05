use std::sync::Arc;

use crate::math::{Rect, Vec2};
use crate::renderer::GpuTexture;

#[derive(Clone, Copy, Debug)]
pub struct DrawTextureParams {
    pub dest_size: Option<Vec2>,
    pub source: Option<Rect>,
    pub rotation: f32,
    pub flip_x: bool,
    pub flip_y: bool,
    /// Rotation pivot in destination-space pixels, relative to the top-left.
    /// `None` rotates around the destination center.
    pub pivot: Option<Vec2>,
}

impl Default for DrawTextureParams {
    fn default() -> Self {
        Self {
            dest_size: None,
            source: None,
            rotation: 0.0,
            flip_x: false,
            flip_y: false,
            pivot: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterMode {
    #[default]
    Linear,
    Nearest,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WrapMode {
    #[default]
    ClampToEdge,
    Repeat,
    MirrorRepeat,
}

#[derive(Clone)]
pub struct RenderTarget {
    texture: Texture2D,
}

impl RenderTarget {
    pub(crate) fn new(texture: Texture2D) -> Self {
        Self { texture }
    }

    #[inline]
    pub fn texture(&self) -> &Texture2D {
        &self.texture
    }

    #[inline]
    pub fn width(&self) -> u32 {
        self.texture.width()
    }

    #[inline]
    pub fn height(&self) -> u32 {
        self.texture.height()
    }

    #[inline]
    pub fn size(&self) -> (u32, u32) {
        self.texture.size()
    }
}

impl std::fmt::Debug for RenderTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RenderTarget")
            .field("width", &self.width())
            .field("height", &self.height())
            .finish()
    }
}

#[derive(Clone)]
pub struct Texture2D(pub(crate) Arc<GpuTexture>);

impl Texture2D {
    #[inline]
    pub fn width(&self) -> u32 {
        self.0.width
    }

    #[inline]
    pub fn height(&self) -> u32 {
        self.0.height
    }

    #[inline]
    pub fn size(&self) -> (u32, u32) {
        (self.0.width, self.0.height)
    }

    #[inline]
    pub fn aspect(&self) -> f32 {
        self.0.width as f32 / self.0.height.max(1) as f32
    }

    #[inline]
    pub fn id(&self) -> u64 {
        self.0.id
    }

    #[inline]
    pub fn wgpu_texture(&self) -> &wgpu::Texture {
        self.0.wgpu_texture()
    }

    #[inline]
    pub fn filter(&self) -> FilterMode {
        self.0.settings().0
    }

    #[inline]
    pub fn set_filter(&self, filter: FilterMode) {
        self.0.set_filter(filter);
    }

    #[inline]
    pub fn wrap(&self) -> WrapMode {
        self.0.settings().1
    }

    #[inline]
    pub fn set_wrap(&self, wrap: WrapMode) {
        self.0.set_wrap(wrap);
    }
}

impl std::fmt::Debug for Texture2D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Texture2D")
            .field("width", &self.0.width)
            .field("height", &self.0.height)
            .field("id", &self.0.id)
            .finish()
    }
}
