use crate::math::Vec2;
use crate::texture::RenderTarget;

#[derive(Clone, Debug)]
pub struct Camera2D {
    pub target: Vec2,
    pub zoom: f32,
    pub rotation: f32,
    pub render_target: Option<RenderTarget>,
}

impl Default for Camera2D {
    fn default() -> Self {
        Self {
            target: Vec2::ZERO,
            zoom: 1.0,
            rotation: 0.0,
            render_target: None,
        }
    }
}

impl Camera2D {
    pub fn new(target: Vec2) -> Self {
        Self {
            target,
            ..Default::default()
        }
    }

    pub fn at(x: f32, y: f32) -> Self {
        Self::new(Vec2::new(x, y))
    }

    pub fn with_zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom;
        self
    }

    pub fn with_rotation(mut self, rotation: f32) -> Self {
        self.rotation = rotation;
        self
    }

    pub fn with_render_target(mut self, target: RenderTarget) -> Self {
        self.render_target = Some(target);
        self
    }
}
