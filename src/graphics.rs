#[cfg(not(target_family = "wasm"))]
use std::path::Path;
use std::sync::Arc;

use winit::window::Window;

use crate::audio::{Audio, Music, MusicParams, Sound};
use crate::camera::Camera2D;
use crate::color::Color;
use crate::config::Config;
use crate::input::{InputState, Key, MouseButton};
use crate::math::{Rect, Vec2, ViewTransform};
use crate::renderer::{
    Globals, Instance, Renderer, KIND_CIRCLE, KIND_ROUND_RECT, KIND_TEXTURE, KIND_TRIANGLE,
};
use crate::text::{Font, FontId};
use crate::texture::Texture2D;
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
}

impl Default for TextParams {
    fn default() -> Self {
        Self {
            font_size: 32.0,
            color: Color::WHITE,
            font: None,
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
    screen_w: f32,
    screen_h: f32,
    dpi: f32,
    clear_color: Color,
    sdf_aa: bool,
    fonts: Vec<Font>,
    default_font: Option<FontId>,
    warned_no_font: bool,
    audio: Option<Audio>,
    audio_failed: bool,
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
        let dpi = window.scale_factor().max(0.5) as f32;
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
            screen_w,
            screen_h,
            dpi,
            clear_color: config.clear_color,
            sdf_aa: config.anti_aliasing.sdf_enabled(),
            fonts,
            default_font,
            warned_no_font: false,
            audio: None,
            audio_failed: false,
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
        let result = self.renderer.present(clear, globals);
        self.input.end_frame();
        result
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        let dpi = self.window.scale_factor().max(0.5) as f32;
        self.dpi = dpi;
        self.screen_w = width.max(1) as f32 / dpi;
        self.screen_h = height.max(1) as f32 / dpi;
        self.renderer.resize(width, height);
    }

    fn make_globals(&self) -> Globals {
        let w = self.screen_w.max(1.0);
        let h = self.screen_h.max(1.0);
        Globals {
            row0: [2.0 / w, 0.0, -1.0, 0.0],
            row1: [0.0, -2.0 / h, 1.0, 0.0],
            params: [
                if self.renderer.srgb() { 1.0 } else { 0.0 },
                if self.sdf_aa { 1.0 } else { 0.0 },
                0.0,
                0.0,
            ],
        }
    }

    fn view_transform(&self) -> ViewTransform {
        match self.camera {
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
        }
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
        self.renderer.push_solid(Instance {
            center: view.point(center).to_array(),
            size: view.size(size).to_array(),
            uv0: [0.0, 0.0],
            uv1: [1.0, 1.0],
            color: color.to_array(),
            radius: radius * view.scale,
            kind,
            border: border * view.scale,
            rotation: rotation + view.rotation,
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
        self.camera = Some(camera);
    }

    pub fn set_default_camera(&mut self) {
        self.camera = None;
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
        let bytes = std::fs::read(path)?;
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
        let bytes = std::fs::read(path)?;
        self.load_music_from_bytes_with(&bytes, params)
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn load_texture(&mut self, path: impl AsRef<Path>) -> Result<Texture2D> {
        let bytes = std::fs::read(path)?;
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
        let view = self.view_transform();
        let center = view.point(Vec2::new(x + w * 0.5, y + h * 0.5));
        let size = view.size(Vec2::new(w, h));
        self.renderer.push(
            &texture.0,
            Instance {
                center: center.to_array(),
                size: size.to_array(),
                uv0: [0.0, 0.0],
                uv1: [1.0, 1.0],
                color: color.to_array(),
                radius: 0.0,
                kind: KIND_TEXTURE,
                border: 0.0,
                rotation: rotation + view.rotation,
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
        let tex_w = texture.width() as f32;
        let tex_h = texture.height() as f32;
        let view = self.view_transform();
        let center = view.point(dest.center());
        let size = view.size(dest.size());
        self.renderer.push(
            &texture.0,
            Instance {
                center: center.to_array(),
                size: size.to_array(),
                uv0: [source.x / tex_w, source.y / tex_h],
                uv1: [(source.x + source.w) / tex_w, (source.y + source.h) / tex_h],
                color: color.to_array(),
                radius: 0.0,
                kind: KIND_TEXTURE,
                border: 0.0,
                rotation: view.rotation,
            },
        );
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn load_font(&mut self, path: impl AsRef<Path>) -> Result<FontId> {
        let bytes = std::fs::read(path)?;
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
                font: None,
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
        if let Some(font) = self.fonts.get_mut(id.0) {
            font.draw(
                &mut self.renderer,
                text,
                x,
                y,
                params.font_size,
                params.color,
                view,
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
