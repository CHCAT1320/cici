use std::sync::Arc;

use crate::renderer::GpuTexture;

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
