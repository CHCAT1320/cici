use crate::math::{Vec2, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Camera3D {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y: f32,
    pub z_near: f32,
    pub z_far: f32,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 0.0, 5.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            fov_y: std::f32::consts::FRAC_PI_3,
            z_near: 0.1,
            z_far: 1000.0,
        }
    }
}

impl Camera3D {
    pub fn new(position: Vec3, target: Vec3, up: Vec3) -> Self {
        Self {
            position,
            target,
            up,
            ..Default::default()
        }
    }

    pub fn with_fov(mut self, fov_y: f32) -> Self {
        self.fov_y = fov_y;
        self
    }

    pub fn with_range(mut self, z_near: f32, z_far: f32) -> Self {
        self.z_near = z_near;
        self.z_far = z_far;
        self
    }

    pub(crate) fn project(&self, point: Vec3, width: f32, height: f32) -> Option<(Vec2, f32)> {
        let forward = (self.target - self.position).normalize();
        if forward.length_squared() <= 0.0 {
            return None;
        }
        let right = forward.cross(self.up).normalize();
        if right.length_squared() <= 0.0 {
            return None;
        }
        let up = right.cross(forward);
        let relative = point - self.position;
        let depth = relative.dot(forward);
        if depth <= self.z_near || depth >= self.z_far {
            return None;
        }
        let aspect = width / height.max(1.0);
        let f = 1.0 / (self.fov_y * 0.5).tan();
        let ndc_x = (relative.dot(right) * f / aspect) / depth;
        let ndc_y = (relative.dot(up) * f) / depth;
        let screen = Vec2::new(
            (ndc_x * 0.5 + 0.5) * width,
            (0.5 - ndc_y * 0.5) * height,
        );
        Some((screen, depth))
    }
}
