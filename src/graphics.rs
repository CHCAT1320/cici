#[cfg(not(target_family = "wasm"))]
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use winit::window::Window;

use crate::audio::{Audio, Music, MusicParams, Sound};
use crate::camera::Camera2D;
use crate::camera3d::Camera3D;
use crate::color::Color;
use crate::config::Config;
use crate::input::{InputState, Key, MouseButton};
use crate::material::Material;
use crate::math::{Rect, Vec2, Vec3, ViewTransform};
use crate::renderer::{
    Globals, Instance, Renderer, SpriteInstance, KIND_CIRCLE, KIND_ELLIPSE, KIND_ROUND_RECT,
    KIND_TEXTURE, KIND_TEXTURED_TRIANGLE, KIND_TRIANGLE,
};
use crate::text::{Font, FontId};
use crate::texture::{RenderTarget, Texture2D};
use crate::{msg, Result};

#[derive(Clone, Copy, Debug, Default)]
pub struct Time {
    pub dt: f32,
    pub elapsed: f32,
    pub frame: u64,
    pub fps: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct TextParams {
    pub font_size: f32,
    pub color: Color,
    pub font: Option<FontId>,
    /// Additional uniform scale applied to `font_size`.
    pub font_scale: f32,
    /// Horizontal scale relative to the vertical scale.
    pub font_scale_aspect: f32,
    /// Rotation around the text origin, in radians.
    pub rotation: f32,
    /// Extra spacing between glyphs, in pixels.
    pub letter_spacing: f32,
}

impl Default for TextParams {
    fn default() -> Self {
        Self {
            font_size: 32.0,
            color: Color::WHITE,
            font: None,
            font_scale: 1.0,
            font_scale_aspect: 1.0,
            rotation: 0.0,
            letter_spacing: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextMeasure {
    pub width: f32,
    pub height: f32,
}

pub struct Graphics {
    window: Arc<Window>,
    renderer: Renderer,
    input: InputState,
    time: Time,
    camera: Option<Camera2D>,
    camera3d: Option<Camera3D>,
    view: ViewTransform,
    screen_w: f32,
    screen_h: f32,
    dpi: f32,
    clear_color: Color,
    sdf_aa: bool,
    pixel_perfect: bool,
    culling: bool,
    fonts: Vec<Font>,
    default_font: Option<FontId>,
    warned_no_font: bool,
    audio: Option<Audio>,
    audio_failed: bool,
    quit_requested: Arc<AtomicBool>,
    render_target: Option<Texture2D>,
    material: Option<Material>,
    clip: [f32; 4],
    viewport: Option<Rect>,
    depth: f32,
}

impl Graphics {
    pub(crate) async fn new(window: Arc<Window>, config: Config) -> Result<Graphics> {
        let mut renderer = Renderer::new(window.clone(), &config).await?;

        let info = &renderer.adapter_info;
        crate::logging::info(&format!(
            "[cici] backend={:?} adapter=\"{}\" driver=\"{}\"",
            info.backend, info.name, info.driver
        ));

        let size = window.inner_size();
        let dpi = if config.pixel_perfect {
            1.0
        } else {
            window.scale_factor().max(0.5) as f32
        };
        let screen_w = size.width.max(1) as f32 / dpi;
        let screen_h = size.height.max(1) as f32 / dpi;
        crate::logging::info(&format!(
            "[cici] window {}x{} physical, dpi {:.3}, logical {}x{}",
            size.width, size.height, dpi, screen_w, screen_h
        ));

        let mut fonts = Vec::new();
        let mut default_font = None;
        if let Some(font) = Font::load_default(&mut renderer) {
            default_font = Some(FontId(0));
            fonts.push(font);
        }

        Ok(Graphics {
            window,
            renderer,
            input: InputState::default(),
            time: Time::default(),
            camera: None,
            camera3d: None,
            view: ViewTransform::IDENTITY,
            screen_w,
            screen_h,
            dpi,
            clear_color: config.clear_color,
            sdf_aa: config.anti_aliasing.sdf_enabled(),
            pixel_perfect: config.pixel_perfect,
            culling: config.culling,
            fonts,
            default_font,
            warned_no_font: false,
            audio: None,
            audio_failed: false,
            quit_requested: Arc::new(AtomicBool::new(false)),
            render_target: None,
            material: None,
            clip: [-1.0, -1.0, 1.0, 1.0],
            viewport: None,
            depth: 1.0,
        })
    }

    pub(crate) fn begin_frame(&mut self, dt: f32, elapsed: f32) {
        self.time.dt = dt;
        self.time.elapsed = elapsed;
        self.time.frame += 1;
        if dt > 0.000_001 {
            let instant = 1.0 / dt;
            self.time.fps = if self.time.fps <= 0.0 {
                instant
            } else {
                self.time.fps * 0.9 + instant * 0.1
            };
        }
    }

    pub(crate) fn present(&mut self) -> Result<()> {
        let globals = self.make_globals();
        let clear = self.clear_color;
        let result = match self.render_target.clone() {
            Some(target) => self.renderer.render_to_texture(&target.0, clear, globals),
            None => self.renderer.present(clear, globals),
        };
        self.input.end_frame();
        result
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        let dpi = if self.pixel_perfect {
            1.0
        } else {
            self.window.scale_factor().max(0.5) as f32
        };
        self.dpi = dpi;
        self.screen_w = width.max(1) as f32 / dpi;
        self.screen_h = height.max(1) as f32 / dpi;
        self.renderer.resize(width, height);
        self.update_view();
    }

    pub fn set_pixel_perfect(&mut self, enabled: bool) {
        self.pixel_perfect = enabled;
        let size = self.window.inner_size();
        self.resize(size.width, size.height);
    }

    pub fn pixel_perfect(&self) -> bool {
        self.pixel_perfect
    }

    fn make_globals(&self) -> Globals {
        let w = self.screen_w.max(1.0);
        let h = self.screen_h.max(1.0);
        let (vx, vy, vw, vh) = match self.viewport {
            Some(rect) => (rect.x, rect.y, rect.w.max(1.0), rect.h.max(1.0)),
            None => (0.0, 0.0, w, h),
        };
        let scale_x = 2.0 * vw / (w * w);
        let scale_y = -2.0 * vh / (h * h);
        let offset_x = 2.0 * vx / w - 1.0;
        let offset_y = 1.0 - 2.0 * vy / h;
        Globals {
            row0: [scale_x, 0.0, offset_x, 0.0],
            row1: [0.0, scale_y, offset_y, 0.0],
            params: [
                if self.renderer.srgb() { 1.0 } else { 0.0 },
                if self.sdf_aa { 1.0 } else { 0.0 },
                0.0,
                0.0,
            ],
        }
    }

    fn view_transform(&self) -> ViewTransform {
        self.view
    }

    #[inline]
    fn visible_aabb(&self, center: Vec2, half: Vec2) -> bool {
        !self.culling
            || (center.x + half.x >= -1.0
                && center.x - half.x <= self.screen_w + 1.0
                && center.y + half.y >= -1.0
                && center.y - half.y <= self.screen_h + 1.0)
    }

    #[inline]
    fn visible_rotated(&self, center: Vec2, size: Vec2, rotation: f32) -> bool {
        if !self.culling {
            return true;
        }
        if rotation == 0.0 {
            return self.visible_aabb(center, size * 0.5);
        }
        let cs = rotation.cos().abs();
        let sn = rotation.sin().abs();
        let half = Vec2::new(
            (size.x * cs + size.y * sn) * 0.5,
            (size.x * sn + size.y * cs) * 0.5,
        );
        self.visible_aabb(center, half)
    }

    fn update_view(&mut self) {
        self.view = match &self.camera {
            None => ViewTransform::IDENTITY,
            Some(camera) => {
                let center = Vec2::new(self.screen_w * 0.5, self.screen_h * 0.5);
                let offset = center - camera.target.rotated(camera.rotation) * camera.zoom;
                ViewTransform {
                    scale: camera.zoom,
                    rotation: camera.rotation,
                    offset,
                }
            }
        };
    }

    fn push_quad(
        &mut self,
        center: Vec2,
        size: Vec2,
        kind: f32,
        radius: f32,
        border: f32,
        rotation: f32,
        color: Color,
    ) {
        let view = self.view_transform();
        let center = view.point(center);
        let size = view.size(size);
        let rotation = rotation + view.rotation;
        if !self.visible_rotated(center, size, rotation) {
            return;
        }
        if kind == KIND_ROUND_RECT
            && radius == 0.0
            && border == 0.0
            && rotation == 0.0
            && !self.renderer.depth_mode()
            && self.material.is_none()
        {
            let left = center.x - size.x * 0.5;
            let top = center.y - size.y * 0.5;
            if left.fract() == 0.0
                && top.fract() == 0.0
                && size.x.fract() == 0.0
                && size.y.fract() == 0.0
            {
                self.renderer.push_solid_sprite(SpriteInstance::new(
                    center.to_array(),
                    size.to_array(),
                    [0.0, 0.0],
                    [1.0, 1.0],
                    color.to_array(),
                    0.0,
                    self.clip,
                ));
                return;
            }
        }
        self.renderer.push_solid(Instance {
            center: center.to_array(),
            size: size.to_array(),
            uv0: [0.0, 0.0],
            uv1: [1.0, 1.0],
            color: color.to_array(),
            radius: radius * view.scale,
            kind,
            border: border * view.scale,
            rotation,
            clip: self.clip,
            depth: self.depth,
            tri_uv0: [0.0, 0.0],
            tri_uv1: [0.0, 0.0],
            tri_uv2: [0.0, 0.0],
        });
    }

    pub fn window(&self) -> &Window {
        &self.window
    }

    pub(crate) fn window_arc(&self) -> Arc<Window> {
        self.window.clone()
    }

    pub fn set_title(&self, title: &str) {
        self.window.set_title(title);
    }

    pub fn request_quit(&self) {
        self.quit_requested.store(true, Ordering::Release);
    }

    pub(crate) fn quit_requested(&self) -> bool {
        self.quit_requested.load(Ordering::Acquire)
    }

    fn rect_to_ndc(&self, x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
        let sw = self.screen_w.max(1.0);
        let sh = self.screen_h.max(1.0);
        [
            2.0 * x / sw - 1.0,
            1.0 - 2.0 * (y + h) / sh,
            2.0 * (x + w) / sw - 1.0,
            1.0 - 2.0 * y / sh,
        ]
    }

    pub fn set_scissor(&mut self, x: f32, y: f32, w: f32, h: f32) {
        if w <= 0.0 || h <= 0.0 {
            self.clear_scissor();
            return;
        }
        self.clip = self.rect_to_ndc(x, y, w, h);
        self.renderer.set_clip_enabled(true);
    }

    pub fn clear_scissor(&mut self) {
        self.clip = [-1.0, -1.0, 1.0, 1.0];
        self.renderer.set_clip_enabled(false);
    }

    pub fn set_viewport(&mut self, x: f32, y: f32, w: f32, h: f32) {
        if w <= 0.0 || h <= 0.0 {
            self.clear_viewport();
            return;
        }
        self.viewport = Some(Rect::new(x, y, w, h));
    }

    pub fn clear_viewport(&mut self) {
        self.viewport = None;
    }

    #[inline]
    pub fn screen_width(&self) -> f32 {
        self.screen_w
    }

    #[inline]
    pub fn screen_height(&self) -> f32 {
        self.screen_h
    }

    #[inline]
    pub fn screen_size(&self) -> Vec2 {
        Vec2::new(self.screen_w, self.screen_h)
    }

    #[inline]
    pub fn dpi_scale(&self) -> f32 {
        self.dpi
    }

    pub fn clear(&mut self, color: Color) {
        self.clear_color = color;
    }

    pub fn clear_background(&mut self, color: Color) {
        self.clear_color = color;
    }

    pub fn set_camera(&mut self, camera: Camera2D) {
        self.set_render_target(camera.render_target.as_ref());
        self.camera = Some(camera);
        self.camera3d = None;
        self.depth = 0.0;
        self.update_view();
        self.renderer.set_depth_mode(false);
    }

    pub fn set_camera_3d(&mut self, camera: Camera3D) {
        self.camera3d = Some(camera);
        self.camera = None;
        self.update_view();
        self.renderer.set_depth_mode(true);
    }

    pub fn camera_3d(&self) -> Option<&Camera3D> {
        self.camera3d.as_ref()
    }

    pub fn set_default_camera(&mut self) {
        self.set_render_target(None);
        self.camera = None;
        self.camera3d = None;
        self.depth = 0.0;
        self.update_view();
        self.renderer.set_depth_mode(false);
    }

    pub fn camera(&self) -> Option<&Camera2D> {
        self.camera.as_ref()
    }

    #[inline]
    pub fn dt(&self) -> f32 {
        self.time.dt
    }

    #[inline]
    pub fn elapsed(&self) -> f32 {
        self.time.elapsed
    }

    #[inline]
    pub fn time(&self) -> f32 {
        self.time.elapsed
    }

    #[inline]
    pub fn frame_count(&self) -> u64 {
        self.time.frame
    }

    #[inline]
    pub fn fps(&self) -> f32 {
        self.time.fps
    }

    pub fn backend_name(&self) -> &'static str {
        match self.renderer.adapter_info.backend {
            wgpu::Backend::Vulkan => "Vulkan",
            wgpu::Backend::Gl => "OpenGL / WebGL",
            wgpu::Backend::Metal => "Metal",
            wgpu::Backend::Dx12 => "DirectX 12",
            wgpu::Backend::BrowserWebGpu => "WebGPU",
            _ => "Unknown",
        }
    }

    pub fn adapter_name(&self) -> &str {
        &self.renderer.adapter_info.name
    }

    /// The `wgpu::Device` used by this context, for custom wgpu resources and compute work.
    pub fn wgpu_device(&self) -> &wgpu::Device {
        self.renderer.device()
    }

    /// The `wgpu::Queue` used by this context.
    pub fn wgpu_queue(&self) -> &wgpu::Queue {
        self.renderer.queue()
    }

    /// The swapchain texture format chosen for the window.
    pub fn surface_format(&self) -> wgpu::TextureFormat {
        self.renderer.surface_format()
    }

    #[inline]
    pub fn input(&self) -> &InputState {
        &self.input
    }

    pub(crate) fn input_mut(&mut self) -> &mut InputState {
        &mut self.input
    }

    pub fn is_key_down(&self, key: Key) -> bool {
        self.input.is_key_down(key)
    }

    pub fn is_key_pressed(&self, key: Key) -> bool {
        self.input.is_key_pressed(key)
    }

    pub fn is_key_released(&self, key: Key) -> bool {
        self.input.is_key_released(key)
    }

    pub fn is_mouse_button_down(&self, button: MouseButton) -> bool {
        self.input.is_mouse_button_down(button)
    }

    pub fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
        self.input.is_mouse_button_pressed(button)
    }

    pub fn is_mouse_button_released(&self, button: MouseButton) -> bool {
        self.input.is_mouse_button_released(button)
    }

    pub fn mouse_position(&self) -> Vec2 {
        self.input.mouse_position()
    }

    pub fn mouse_x(&self) -> f32 {
        self.input.mouse_x()
    }

    pub fn mouse_y(&self) -> f32 {
        self.input.mouse_y()
    }

    pub fn mouse_wheel(&self) -> Vec2 {
        self.input.mouse_wheel()
    }

    pub fn typed_text(&self) -> &str {
        self.input.typed_text()
    }

    pub fn shift_down(&self) -> bool {
        self.input.shift_down()
    }

    pub fn draw_calls(&self) -> u32 {
        self.renderer.draw_calls()
    }

    pub fn batch_count(&self) -> u32 {
        self.renderer.batch_count()
    }

    pub fn instance_count(&self) -> u32 {
        self.renderer.instance_count()
    }

    pub fn ctrl_down(&self) -> bool {
        self.input.ctrl_down()
    }

    pub fn alt_down(&self) -> bool {
        self.input.alt_down()
    }

    pub fn draw_rectangle(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        self.push_quad(
            Vec2::new(x + w * 0.5, y + h * 0.5),
            Vec2::new(w, h),
            KIND_ROUND_RECT,
            0.0,
            0.0,
            0.0,
            color,
        );
    }

    pub fn draw_rect(&mut self, rect: Rect, color: Color) {
        self.draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
    }

    pub fn draw_rectangle_lines(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        thickness: f32,
        color: Color,
    ) {
        if w <= 0.0 || h <= 0.0 || thickness <= 0.0 {
            return;
        }
        self.push_quad(
            Vec2::new(x + w * 0.5, y + h * 0.5),
            Vec2::new(w, h),
            KIND_ROUND_RECT,
            0.0,
            thickness,
            0.0,
            color,
        );
    }

    pub fn draw_rounded_rectangle(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        color: Color,
    ) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        self.push_quad(
            Vec2::new(x + w * 0.5, y + h * 0.5),
            Vec2::new(w, h),
            KIND_ROUND_RECT,
            radius,
            0.0,
            0.0,
            color,
        );
    }

    pub fn draw_rounded_rectangle_lines(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        thickness: f32,
        color: Color,
    ) {
        if w <= 0.0 || h <= 0.0 || thickness <= 0.0 {
            return;
        }
        self.push_quad(
            Vec2::new(x + w * 0.5, y + h * 0.5),
            Vec2::new(w, h),
            KIND_ROUND_RECT,
            radius,
            thickness,
            0.0,
            color,
        );
    }

    pub fn draw_rectangle_rotated(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        rotation: f32,
        color: Color,
    ) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        self.push_quad(
            Vec2::new(x + w * 0.5, y + h * 0.5),
            Vec2::new(w, h),
            KIND_ROUND_RECT,
            0.0,
            0.0,
            rotation,
            color,
        );
    }

    pub fn draw_rounded_rectangle_rotated(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        rotation: f32,
        color: Color,
    ) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        self.push_quad(
            Vec2::new(x + w * 0.5, y + h * 0.5),
            Vec2::new(w, h),
            KIND_ROUND_RECT,
            radius,
            0.0,
            rotation,
            color,
        );
    }

    pub fn draw_circle(&mut self, x: f32, y: f32, radius: f32, color: Color) {
        if radius <= 0.0 {
            return;
        }
        self.push_quad(
            Vec2::new(x, y),
            Vec2::splat(radius * 2.0),
            KIND_CIRCLE,
            0.0,
            0.0,
            0.0,
            color,
        );
    }

    pub fn draw_circle_lines(&mut self, x: f32, y: f32, radius: f32, thickness: f32, color: Color) {
        if radius <= 0.0 || thickness <= 0.0 {
            return;
        }
        self.push_quad(
            Vec2::new(x, y),
            Vec2::splat(radius * 2.0),
            KIND_CIRCLE,
            0.0,
            thickness,
            0.0,
            color,
        );
    }

    pub fn draw_ellipse(&mut self, x: f32, y: f32, rx: f32, ry: f32, color: Color) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        self.push_quad(
            Vec2::new(x, y),
            Vec2::new(rx * 2.0, ry * 2.0),
            KIND_ELLIPSE,
            0.0,
            0.0,
            0.0,
            color,
        );
    }

    pub fn draw_ellipse_lines(
        &mut self,
        x: f32,
        y: f32,
        rx: f32,
        ry: f32,
        thickness: f32,
        color: Color,
    ) {
        if rx <= 0.0 || ry <= 0.0 || thickness <= 0.0 {
            return;
        }
        self.push_quad(
            Vec2::new(x, y),
            Vec2::new(rx * 2.0, ry * 2.0),
            KIND_ELLIPSE,
            0.0,
            thickness,
            0.0,
            color,
        );
    }

    pub fn draw_triangle_lines(
        &mut self,
        a: Vec2,
        b: Vec2,
        c: Vec2,
        thickness: f32,
        color: Color,
    ) {
        self.draw_line(a.x, a.y, b.x, b.y, thickness, color);
        self.draw_line(b.x, b.y, c.x, c.y, thickness, color);
        self.draw_line(c.x, c.y, a.x, a.y, thickness, color);
    }

    pub fn draw_polygon_lines(&mut self, points: &[Vec2], thickness: f32, color: Color) {
        if points.len() < 2 {
            return;
        }
        for i in 0..points.len() {
            let a = points[i];
            let b = points[(i + 1) % points.len()];
            self.draw_line(a.x, a.y, b.x, b.y, thickness, color);
        }
    }

    pub fn draw_arc(
        &mut self,
        center: Vec2,
        radius: f32,
        start_angle: f32,
        end_angle: f32,
        segments: u32,
        thickness: f32,
        color: Color,
    ) {
        if radius <= 0.0 || segments == 0 {
            return;
        }
        let segments = segments.max(1);
        let mut prev = Vec2::new(
            center.x + radius * start_angle.cos(),
            center.y + radius * start_angle.sin(),
        );
        for i in 1..=segments {
            let t = start_angle + (end_angle - start_angle) * i as f32 / segments as f32;
            let next = Vec2::new(
                center.x + radius * t.cos(),
                center.y + radius * t.sin(),
            );
            self.draw_line(prev.x, prev.y, next.x, next.y, thickness, color);
            prev = next;
        }
    }

    pub fn draw_ring(&mut self, center: Vec2, radius: f32, thickness: f32, color: Color) {
        self.draw_circle_lines(center.x, center.y, radius, thickness, color);
    }

    pub fn draw_polyline(&mut self, points: &[Vec2], thickness: f32, color: Color) {
        if points.len() < 2 {
            return;
        }
        for pair in points.windows(2) {
            self.draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, thickness, color);
        }
    }

    pub fn draw_line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, color: Color) {
        let a = Vec2::new(x1, y1);
        let b = Vec2::new(x2, y2);
        let delta = b - a;
        let length = delta.length();
        let thickness = thickness.max(0.0001);
        if length < 0.0001 {
            self.draw_circle(x1, y1, thickness * 0.5, color);
            return;
        }
        self.push_quad(
            (a + b) * 0.5,
            Vec2::new(length + thickness, thickness),
            KIND_ROUND_RECT,
            thickness * 0.5,
            0.0,
            delta.y.atan2(delta.x),
            color,
        );
    }

    pub fn draw_triangle(&mut self, a: Vec2, b: Vec2, c: Vec2, color: Color) {
        let view = self.view_transform();
        let a = view.point(a);
        let b = view.point(b);
        let c = view.point(c);
        let min_x = a.x.min(b.x).min(c.x);
        let min_y = a.y.min(b.y).min(c.y);
        let max_x = a.x.max(b.x).max(c.x);
        let max_y = a.y.max(b.y).max(c.y);
        let center = Vec2::new((min_x + max_x) * 0.5, (min_y + max_y) * 0.5);
        let half = Vec2::new(
            ((max_x - min_x) * 0.5).max(0.0001),
            ((max_y - min_y) * 0.5).max(0.0001),
        );
        if !self.visible_aabb(center, half) {
            return;
        }
        let p0 = (a - center) / half;
        let p1 = (b - center) / half;
        let p2 = (c - center) / half;
        self.renderer.push_solid(Instance {
            center: center.to_array(),
            size: (half * 2.0).to_array(),
            uv0: p0.to_array(),
            uv1: p1.to_array(),
            color: color.to_array(),
            radius: p2.x,
            kind: KIND_TRIANGLE,
            border: p2.y,
            rotation: 0.0,
            clip: self.clip,
            depth: self.depth,
            tri_uv0: [0.0, 0.0],
            tri_uv1: [0.0, 0.0],
            tri_uv2: [0.0, 0.0],
        });
    }

    pub fn draw_polygon(&mut self, points: &[Vec2], color: Color) {
        if points.len() < 3 {
            return;
        }
        for i in 1..points.len() - 1 {
            self.draw_triangle(points[0], points[i], points[i + 1], color);
        }
    }

    pub fn set_depth(&mut self, depth: f32) {
        self.depth = depth.clamp(0.0, 1.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_triangle_textured(
        &mut self,
        texture: &Texture2D,
        a: Vec2,
        b: Vec2,
        c: Vec2,
        uv0: Vec2,
        uv1: Vec2,
        uv2: Vec2,
        color: Color,
        depth: f32,
    ) {
        let min_x = a.x.min(b.x).min(c.x);
        let min_y = a.y.min(b.y).min(c.y);
        let max_x = a.x.max(b.x).max(c.x);
        let max_y = a.y.max(b.y).max(c.y);
        let center = Vec2::new((min_x + max_x) * 0.5, (min_y + max_y) * 0.5);
        let half = Vec2::new(
            ((max_x - min_x) * 0.5).max(0.0001),
            ((max_y - min_y) * 0.5).max(0.0001),
        );
        let p0 = (a - center) / half;
        let p1 = (b - center) / half;
        let p2 = (c - center) / half;
        self.renderer.push(
            &texture.0,
            Instance {
                center: center.to_array(),
                size: (half * 2.0).to_array(),
                uv0: p0.to_array(),
                uv1: p1.to_array(),
                color: color.to_array(),
                radius: p2.x,
                kind: KIND_TEXTURED_TRIANGLE,
                border: p2.y,
                rotation: 0.0,
                clip: self.clip,
                depth: depth.clamp(0.0, 1.0),
                tri_uv0: uv0.to_array(),
                tri_uv1: uv1.to_array(),
                tri_uv2: uv2.to_array(),
            },
        );
    }

    pub fn draw_triangle_depth(&mut self, a: Vec2, b: Vec2, c: Vec2, color: Color, depth: f32) {
        let previous = self.depth;
        self.set_depth(depth);
        self.draw_triangle(a, b, c, color);
        self.depth = previous;
    }

    pub fn draw_polygon_depth(&mut self, points: &[Vec2], color: Color, depth: f32) {
        let previous = self.depth;
        self.set_depth(depth);
        self.draw_polygon(points, color);
        self.depth = previous;
    }

    pub fn draw_line_depth(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        thickness: f32,
        color: Color,
        depth: f32,
    ) {
        let previous = self.depth;
        self.set_depth(depth);
        self.draw_line(x1, y1, x2, y2, thickness, color);
        self.depth = previous;
    }

    fn depth_ndc(&self, view_depth: f32) -> f32 {
        match self.camera3d {
            Some(camera) => {
                ((view_depth - camera.z_near) / (camera.z_far - camera.z_near)).clamp(0.0, 1.0)
            }
            None => 0.0,
        }
    }

    pub fn project_3d(&self, point: Vec3) -> Option<Vec2> {
        let camera = self.camera3d?;
        camera
            .project(point, self.screen_w, self.screen_h)
            .map(|(screen, _)| screen)
    }

    pub fn draw_line_3d(&mut self, start: Vec3, end: Vec3, color: Color) {
        let Some(camera) = self.camera3d else {
            return;
        };
        if let (Some((a, da)), Some((b, db))) = (
            camera.project(start, self.screen_w, self.screen_h),
            camera.project(end, self.screen_w, self.screen_h),
        ) {
            let depth = self.depth_ndc((da + db) * 0.5);
            self.draw_line_depth(a.x, a.y, b.x, b.y, 1.0, color, depth);
        }
    }

    pub fn draw_triangle_3d(&mut self, a: Vec3, b: Vec3, c: Vec3, color: Color) {
        let Some(camera) = self.camera3d else {
            return;
        };
        if let (Some((a, da)), Some((b, db)), Some((c, dc))) = (
            camera.project(a, self.screen_w, self.screen_h),
            camera.project(b, self.screen_w, self.screen_h),
            camera.project(c, self.screen_w, self.screen_h),
        ) {
            let depth = self.depth_ndc((da + db + dc) / 3.0);
            self.draw_triangle_depth(a, b, c, color, depth);
        }
    }

    pub fn draw_cube(&mut self, center: Vec3, size: Vec3, color: Color) {
        let h = size * 0.5;
        let p = [
            center + Vec3::new(-h.x, -h.y, -h.z),
            center + Vec3::new(h.x, -h.y, -h.z),
            center + Vec3::new(h.x, h.y, -h.z),
            center + Vec3::new(-h.x, h.y, -h.z),
            center + Vec3::new(-h.x, -h.y, h.z),
            center + Vec3::new(h.x, -h.y, h.z),
            center + Vec3::new(h.x, h.y, h.z),
            center + Vec3::new(-h.x, h.y, h.z),
        ];
        let faces: [([usize; 4], f32); 6] = [
            ([4, 5, 6, 7], 1.0),
            ([1, 0, 3, 2], 0.7),
            ([0, 4, 7, 3], 0.82),
            ([5, 1, 2, 6], 0.9),
            ([3, 7, 6, 2], 1.0),
            ([0, 1, 5, 4], 0.62),
        ];
        let mut draw: Vec<(f32, [Vec2; 4], Color)> = Vec::new();
        if let Some(camera) = self.camera3d {
            for (indices, shade) in faces {
                let projected: Vec<Option<(Vec2, f32)>> = indices
                    .iter()
                    .map(|&i| camera.project(p[i], self.screen_w, self.screen_h))
                    .collect();
                if projected.iter().any(|p| p.is_none()) {
                    continue;
                }
                let depth = projected
                    .iter()
                    .map(|p| p.unwrap().1)
                    .sum::<f32>()
                    / 4.0;
                let mut points = [Vec2::ZERO; 4];
                for (slot, value) in points.iter_mut().zip(projected.iter()) {
                    *slot = value.unwrap().0;
                }
                let shaded = Color::new(
                    color.r * shade,
                    color.g * shade,
                    color.b * shade,
                    color.a,
                );
                draw.push((depth, points, shaded));
            }
        }
        draw.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (depth, points, shaded) in draw {
            let depth = self.depth_ndc(depth);
            self.draw_polygon_depth(&points, shaded, depth);
        }
    }

    pub fn draw_cube_wires(&mut self, center: Vec3, size: Vec3, color: Color) {
        let h = size * 0.5;
        let p = [
            center + Vec3::new(-h.x, -h.y, -h.z),
            center + Vec3::new(h.x, -h.y, -h.z),
            center + Vec3::new(h.x, h.y, -h.z),
            center + Vec3::new(-h.x, h.y, -h.z),
            center + Vec3::new(-h.x, -h.y, h.z),
            center + Vec3::new(h.x, -h.y, h.z),
            center + Vec3::new(h.x, h.y, h.z),
            center + Vec3::new(-h.x, h.y, h.z),
        ];
        let edges = [
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
        ];
        for (a, b) in edges {
            self.draw_line_3d(p[a], p[b], color);
        }
    }

    pub fn draw_sphere(&mut self, center: Vec3, radius: f32, color: Color) {
        let Some(camera) = self.camera3d else {
            return;
        };
        let lat = 10usize;
        let lon = 16usize;
        let mut draw: Vec<(f32, [Vec2; 4], Color)> = Vec::new();
        for i in 0..lat {
            let v0 = i as f32 / lat as f32;
            let v1 = (i + 1) as f32 / lat as f32;
            let theta0 = v0 * std::f32::consts::PI;
            let theta1 = v1 * std::f32::consts::PI;
            for j in 0..lon {
                let u0 = j as f32 / lon as f32;
                let u1 = (j + 1) as f32 / lon as f32;
                let phi0 = u0 * std::f32::consts::TAU;
                let phi1 = u1 * std::f32::consts::TAU;
                let point = |theta: f32, phi: f32| {
                    center
                        + Vec3::new(
                            theta.sin() * phi.cos(),
                            theta.cos(),
                            theta.sin() * phi.sin(),
                        ) * radius
                };
                let corners = [
                    point(theta0, phi0),
                    point(theta0, phi1),
                    point(theta1, phi1),
                    point(theta1, phi0),
                ];
                let projected: Vec<Option<(Vec2, f32)>> = corners
                    .iter()
                    .map(|&p| camera.project(p, self.screen_w, self.screen_h))
                    .collect();
                if projected.iter().any(|p| p.is_none()) {
                    continue;
                }
                let depth = projected.iter().map(|p| p.unwrap().1).sum::<f32>() / 4.0;
                let mut points = [Vec2::ZERO; 4];
                for (slot, value) in points.iter_mut().zip(projected.iter()) {
                    *slot = value.unwrap().0;
                }
                let shade = 0.55 + 0.45 * (1.0 - v0);
                let shaded = Color::new(
                    color.r * shade,
                    color.g * shade,
                    color.b * shade,
                    color.a,
                );
                draw.push((depth, points, shaded));
            }
        }
        draw.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (depth, points, shaded) in draw {
            let depth = self.depth_ndc(depth);
            self.draw_polygon_depth(&points, shaded, depth);
        }
    }

    pub fn draw_plane(&mut self, center: Vec3, size: Vec2, color: Color) {
        let hx = size.x * 0.5;
        let hz = size.y * 0.5;
        let corners = [
            center + Vec3::new(-hx, 0.0, -hz),
            center + Vec3::new(hx, 0.0, -hz),
            center + Vec3::new(hx, 0.0, hz),
            center + Vec3::new(-hx, 0.0, hz),
        ];
        let Some(camera) = self.camera3d else {
            return;
        };
        let projected = [
            camera.project(corners[0], self.screen_w, self.screen_h),
            camera.project(corners[1], self.screen_w, self.screen_h),
            camera.project(corners[2], self.screen_w, self.screen_h),
            camera.project(corners[3], self.screen_w, self.screen_h),
        ];
        if projected.iter().all(|p| p.is_some()) {
            let points = [
                projected[0].unwrap().0,
                projected[1].unwrap().0,
                projected[2].unwrap().0,
                projected[3].unwrap().0,
            ];
            let depth = projected.iter().map(|p| p.unwrap().1).sum::<f32>() / 4.0;
            let depth = self.depth_ndc(depth);
            self.draw_polygon_depth(&points, color, depth);
        }
    }

    pub fn draw_model(&mut self, model: &crate::Model, position: Vec3, scale: f32, color: Color) {
        let Some(camera) = self.camera3d else {
            return;
        };
        let light = Vec3::new(0.4, 0.8, 0.3).normalize();
        let mut draw: Vec<(f32, [Vec2; 3], Color)> = Vec::new();
        for triangle in &model.triangles {
            let a = model.vertices[triangle.indices[0] as usize] * scale + position;
            let b = model.vertices[triangle.indices[1] as usize] * scale + position;
            let c = model.vertices[triangle.indices[2] as usize] * scale + position;
            let pa = camera.project(a, self.screen_w, self.screen_h);
            let pb = camera.project(b, self.screen_w, self.screen_h);
            let pc = camera.project(c, self.screen_w, self.screen_h);
            let (Some(pa), Some(pb), Some(pc)) = (pa, pb, pc) else {
                continue;
            };
            let shade = 0.45 + 0.55 * triangle.normal.dot(light).abs();
            let shaded = Color::new(
                color.r * shade,
                color.g * shade,
                color.b * shade,
                color.a,
            );
            let depth = (pa.1 + pb.1 + pc.1) / 3.0;
            draw.push((depth, [pa.0, pb.0, pc.0], shaded));
        }
        draw.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (depth, points, shaded) in draw {
            let depth = self.depth_ndc(depth);
            self.draw_triangle_depth(points[0], points[1], points[2], shaded, depth);
        }
    }

    pub fn draw_model_textured(
        &mut self,
        model: &crate::Model,
        position: Vec3,
        scale: f32,
        texture: &Texture2D,
        color: Color,
    ) {
        let Some(camera) = self.camera3d else {
            return;
        };
        let light = Vec3::new(0.4, 0.8, 0.3).normalize();
        let mut draw: Vec<(f32, [Vec2; 3], [Vec2; 3], Color)> = Vec::new();
        for triangle in &model.triangles {
            let a = model.vertices[triangle.indices[0] as usize] * scale + position;
            let b = model.vertices[triangle.indices[1] as usize] * scale + position;
            let c = model.vertices[triangle.indices[2] as usize] * scale + position;
            let pa = camera.project(a, self.screen_w, self.screen_h);
            let pb = camera.project(b, self.screen_w, self.screen_h);
            let pc = camera.project(c, self.screen_w, self.screen_h);
            let (Some(pa), Some(pb), Some(pc)) = (pa, pb, pc) else {
                continue;
            };
            let shade = 0.55 + 0.45 * triangle.normal.dot(light).abs();
            let shaded = Color::new(
                color.r * shade,
                color.g * shade,
                color.b * shade,
                color.a,
            );
            let depth = (pa.1 + pb.1 + pc.1) / 3.0;
            draw.push((depth, [pa.0, pb.0, pc.0], triangle.uvs, shaded));
        }
        draw.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (depth, points, uvs, shaded) in draw {
            let depth = self.depth_ndc(depth);
            self.draw_triangle_textured(
                texture, points[0], points[1], points[2], uvs[0], uvs[1], uvs[2], shaded, depth,
            );
        }
    }

    /// Lazily initializes and returns the audio engine.
    ///
    /// Returns `None` when no audio device is available. Initialization is
    /// deferred until the first call so apps that do not use audio never touch
    /// the device.
    pub fn audio(&mut self) -> Option<&mut Audio> {
        if self.audio.is_none() && !self.audio_failed {
            match Audio::new() {
                Ok(audio) => {
                    crate::logging::info("[cici] audio ready");
                    self.audio = Some(audio);
                }
                Err(err) => {
                    crate::logging::error(&format!("[cici] audio unavailable: {err}"));
                    self.audio_failed = true;
                }
            }
        }
        self.audio.as_mut()
    }

    fn audio_mut(&mut self) -> Result<&mut Audio> {
        self.audio()
            .ok_or_else(|| msg("audio is unavailable on this device"))
    }

    pub fn load_sound_from_bytes(&mut self, bytes: &[u8]) -> Result<Sound> {
        self.audio_mut()?.load_sound(bytes.to_vec())
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn load_sound(&mut self, path: impl AsRef<Path>) -> Result<Sound> {
        let bytes = std::fs::read(crate::path::resolve(path))?;
        self.load_sound_from_bytes(&bytes)
    }

    pub fn load_music_from_bytes(&mut self, bytes: &[u8]) -> Result<Music> {
        self.load_music_from_bytes_with(bytes, MusicParams::default())
    }

    pub fn load_music_from_bytes_with(
        &mut self,
        bytes: &[u8],
        params: MusicParams,
    ) -> Result<Music> {
        self.audio_mut()?.load_music(bytes.to_vec(), params)
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn load_music(&mut self, path: impl AsRef<Path>) -> Result<Music> {
        self.load_music_with(path, MusicParams::default())
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn load_music_with(
        &mut self,
        path: impl AsRef<Path>,
        params: MusicParams,
    ) -> Result<Music> {
        let bytes = std::fs::read(crate::path::resolve(path))?;
        self.load_music_from_bytes_with(&bytes, params)
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn load_texture(&mut self, path: impl AsRef<Path>) -> Result<Texture2D> {
        let bytes = std::fs::read(crate::path::resolve(path))?;
        self.load_texture_from_bytes(&bytes)
    }

    pub fn load_texture_from_bytes(&mut self, bytes: &[u8]) -> Result<Texture2D> {
        let image = image::load_from_memory(bytes)?.to_rgba8();
        let (width, height) = image.dimensions();
        Ok(self.create_texture(width, height, image.as_raw()))
    }

    pub fn create_texture(&mut self, width: u32, height: u32, data: &[u8]) -> Texture2D {
        assert_eq!(
            data.len(),
            (width.max(1) * height.max(1) * 4) as usize,
            "texture data must contain exactly width * height * 4 bytes of RGBA"
        );
        let format = self.renderer.user_texture_format();
        Texture2D(self.renderer.new_texture(
            width.max(1),
            height.max(1),
            format,
            Some(data),
            "cici texture",
        ))
    }

    /// Wraps an existing wgpu texture so it can be drawn with `draw_texture`.
    ///
    /// The texture must be a filterable 2D color texture (for example
    /// `Rgba8Unorm`) and must have `TEXTURE_BINDING` usage.
    pub fn texture_from_wgpu(&mut self, texture: wgpu::Texture) -> Texture2D {
        Texture2D(self.renderer.wrap_texture(texture))
    }

    pub fn create_render_target(&mut self, width: u32, height: u32) -> RenderTarget {
        RenderTarget::new(Texture2D(
            self.renderer.new_render_target(width.max(1), height.max(1)),
        ))
    }

    pub fn set_render_target(&mut self, target: Option<&RenderTarget>) {
        let next = target.map(|target| target.texture().clone());
        let same = match (&self.render_target, &next) {
            (None, None) => true,
            (Some(a), Some(b)) => a.id() == b.id(),
            _ => false,
        };
        if same {
            return;
        }
        if self.renderer.has_work() {
            let globals = self.make_globals();
            let clear = self.clear_color;
            if let Some(current) = self.render_target.clone() {
                if let Err(err) = self.renderer.render_to_texture(&current.0, clear, globals) {
                    crate::logging::error(&format!("[cici] render target error: {err}"));
                }
            } else if let Err(err) = self.renderer.present(clear, globals) {
                crate::logging::error(&format!("[cici] render error: {err}"));
            }
        }
        self.render_target = next;
    }

    pub fn clear_render_target(&mut self) {
        self.render_target = None;
    }

    pub fn read_texture(&self, texture: &Texture2D) -> Result<crate::Image> {
        self.renderer.read_texture(&texture.0)
    }

    pub(crate) fn create_material(
        &self,
        fragment: &str,
        uniforms: &[u8],
    ) -> Result<Material> {
        Ok(Material {
            inner: self.renderer.create_material(fragment, uniforms)?,
        })
    }

    pub fn set_material(&mut self, material: Option<&Material>) {
        self.material = material.cloned();
        self.renderer
            .set_material(material.map(|material| material.inner.clone()));
    }

    pub fn clear_material(&mut self) {
        self.material = None;
        self.renderer.set_material(None);
    }

    pub fn material(&self) -> Option<&Material> {
        self.material.as_ref()
    }

    /// Renders the current frame to an offscreen image and returns its pixels.
    ///
    /// The captured image is also queued as a full-screen texture so the
    /// visible frame stays intact.
    pub fn get_screen_data(&mut self) -> Result<crate::Image> {
        let size = self.window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);
        let target = self.renderer.new_render_target(width, height);
        let globals = self.make_globals();
        let clear = self.clear_color;
        self.renderer.render_to_texture(&target, clear, globals)?;
        let image = self.renderer.read_texture(&target)?;

        let texture = Texture2D(target);
        let previous_depth = self.renderer.depth_mode();
        self.renderer.set_depth_mode(false);
        self.renderer.push(
            &texture.0,
            Instance {
                center: [self.screen_w * 0.5, self.screen_h * 0.5],
                size: [self.screen_w, self.screen_h],
                uv0: [0.0, 0.0],
                uv1: [1.0, 1.0],
                color: Color::WHITE.to_array(),
                radius: 0.0,
                kind: KIND_TEXTURE,
                border: 0.0,
                rotation: 0.0,
                clip: [-1.0, -1.0, 1.0, 1.0],
                depth: 0.0,
                tri_uv0: [0.0, 0.0],
                tri_uv1: [0.0, 0.0],
                tri_uv2: [0.0, 0.0],
            },
        );
        self.renderer.set_depth_mode(previous_depth);
        Ok(image)
    }

    /// Queues an extra raw wgpu render pass for the current frame.
    ///
    /// The callback runs after cici's main pass on the active target (window
    /// surface or render target). Use it for custom pipelines and shaders.
    pub fn on_render_pass<F>(&mut self, callback: F)
    where
        F: FnOnce(
                &wgpu::Device,
                &wgpu::Queue,
                &wgpu::TextureView,
                &mut wgpu::CommandEncoder,
            ) + 'static,
    {
        self.renderer.push_render_pass(callback);
    }

    pub fn generate_texture<F>(&mut self, width: u32, height: u32, mut pixel: F) -> Texture2D
    where
        F: FnMut(u32, u32) -> Color,
    {
        let width = width.max(1);
        let height = height.max(1);
        let mut data = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            for x in 0..width {
                data.extend_from_slice(&pixel(x, y).to_rgba8());
            }
        }
        self.create_texture(width, height, &data)
    }

    pub fn draw_texture(&mut self, texture: &Texture2D, x: f32, y: f32, color: Color) {
        let width = texture.width() as f32;
        let height = texture.height() as f32;
        self.draw_texture_ex(texture, x, y, width, height, 0.0, color);
    }

    pub fn draw_texture_ex(
        &mut self,
        texture: &Texture2D,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        rotation: f32,
        color: Color,
    ) {
        self.push_texture(
            texture,
            Vec2::new(x, y),
            Vec2::new(w, h),
            rotation,
            color,
            None,
            false,
            false,
            None,
        );
    }

    pub fn draw_texture_params(
        &mut self,
        texture: &Texture2D,
        x: f32,
        y: f32,
        color: Color,
        params: crate::texture::DrawTextureParams,
    ) {
        let size = params.dest_size.unwrap_or_else(|| {
            Vec2::new(texture.width() as f32, texture.height() as f32)
        });
        self.push_texture(
            texture,
            Vec2::new(x, y),
            size,
            params.rotation,
            color,
            params.source,
            params.flip_x,
            params.flip_y,
            params.pivot,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn push_texture(
        &mut self,
        texture: &Texture2D,
        pos: Vec2,
        size: Vec2,
        rotation: f32,
        color: Color,
        source: Option<Rect>,
        flip_x: bool,
        flip_y: bool,
        pivot: Option<Vec2>,
    ) {
        let tex_w = texture.width() as f32;
        let tex_h = texture.height() as f32;
        let (mut u0, mut v0, mut u1, mut v1) = match source {
            Some(source) => (
                source.x / tex_w,
                source.y / tex_h,
                (source.x + source.w) / tex_w,
                (source.y + source.h) / tex_h,
            ),
            None => (0.0, 0.0, 1.0, 1.0),
        };
        if flip_x {
            std::mem::swap(&mut u0, &mut u1);
        }
        if flip_y {
            std::mem::swap(&mut v0, &mut v1);
        }

        let local_center = Vec2::new(size.x * 0.5, size.y * 0.5);
        let pivot = pivot.unwrap_or(local_center);
        let center_world = if rotation == 0.0 {
            pos + local_center
        } else {
            let offset = local_center - pivot;
            let cs = rotation.cos();
            let sn = rotation.sin();
            let rotated =
                Vec2::new(offset.x * cs - offset.y * sn, offset.x * sn + offset.y * cs);
            pos + pivot + rotated
        };

        let view = self.view_transform();
        let center = view.point(center_world);
        let size = view.size(size);
        if !self.visible_rotated(center, size, rotation + view.rotation) {
            return;
        }
        if !self.renderer.depth_mode() && self.material.is_none() {
            self.renderer.push_sprite(
                &texture.0,
                SpriteInstance::new(
                    center.to_array(),
                    size.to_array(),
                    [u0, v0],
                    [u1, v1],
                    color.to_array(),
                    rotation + view.rotation,
                    self.clip,
                ),
            );
            return;
        }
        self.renderer.push(
            &texture.0,
            Instance {
                center: center.to_array(),
                size: size.to_array(),
                uv0: [u0, v0],
                uv1: [u1, v1],
                color: color.to_array(),
                radius: 0.0,
                kind: KIND_TEXTURE,
                border: 0.0,
                rotation: rotation + view.rotation,
                clip: self.clip,
                depth: self.depth,
                tri_uv0: [0.0, 0.0],
                tri_uv1: [0.0, 0.0],
                tri_uv2: [0.0, 0.0],
            },
        );
    }

    pub fn draw_texture_rect(
        &mut self,
        texture: &Texture2D,
        dest: Rect,
        source: Rect,
        color: Color,
    ) {
        self.push_texture(
            texture,
            Vec2::new(dest.x, dest.y),
            Vec2::new(dest.w, dest.h),
            0.0,
            color,
            Some(source),
            false,
            false,
            None,
        );
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn load_font(&mut self, path: impl AsRef<Path>) -> Result<FontId> {
        let bytes = std::fs::read(crate::path::resolve(path))?;
        self.load_font_from_bytes(bytes)
    }

    pub fn load_font_from_bytes(&mut self, bytes: Vec<u8>) -> Result<FontId> {
        let font = Font::from_bytes(&mut self.renderer, bytes)?;
        self.fonts.push(font);
        let id = FontId(self.fonts.len() - 1);
        if self.default_font.is_none() {
            self.default_font = Some(id);
        }
        Ok(id)
    }

    pub fn set_default_font(&mut self, font: FontId) {
        if (font.0) < self.fonts.len() {
            self.default_font = Some(font);
        }
    }

    pub fn default_font(&self) -> Option<FontId> {
        self.default_font
    }

    pub fn draw_text(&mut self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        self.draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font_size: size,
                color,
                ..Default::default()
            },
        );
    }

    pub fn draw_text_ex(&mut self, text: &str, x: f32, y: f32, params: TextParams) {
        let id = match params.font.or(self.default_font) {
            Some(id) => id,
            None => {
                if !self.warned_no_font {
                    crate::logging::error(
                        "[cici] no font available; use Graphics::load_font_from_bytes to provide one",
                    );
                    self.warned_no_font = true;
                }
                return;
            }
        };
        let view = self.view_transform();
        let sprite = !self.renderer.depth_mode() && self.material.is_none();
        if let Some(font) = self.fonts.get_mut(id.0) {
            font.draw(
                &mut self.renderer,
                text,
                x,
                y,
                params.font_size * params.font_scale,
                params.font_scale_aspect,
                params.rotation,
                params.letter_spacing,
                params.color,
                view,
                self.clip,
                self.depth,
                sprite,
                self.culling.then_some((self.screen_w, self.screen_h)),
            );
        }
    }

    pub fn measure_text(&self, text: &str, size: f32) -> TextMeasure {
        match self.default_font.and_then(|id| self.fonts.get(id.0)) {
            Some(font) => {
                let (width, height) = font.measure(text, size);
                TextMeasure { width, height }
            }
            None => TextMeasure::default(),
        }
    }

    pub fn measure_text_ex(&self, text: &str, size: f32, font: FontId) -> TextMeasure {
        match self.fonts.get(font.0) {
            Some(font) => {
                let (width, height) = font.measure(text, size);
                TextMeasure { width, height }
            }
            None => TextMeasure::default(),
        }
    }
}
