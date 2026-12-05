use std::cell::Cell;
use std::path::Path;
use std::ptr;
use std::sync::Arc;

use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::window::{CursorGrabMode, CursorIcon, Fullscreen, Icon, Window, WindowLevel};

use crate::audio::{Audio, Music, MusicParams, Sound};
use crate::camera::Camera2D;
use crate::color::Color;
use crate::graphics::{Graphics, TextMeasure, TextParams};
use crate::image::Image;
use crate::input::{Key, MouseButton};
use crate::math::{Rect, Vec2};
use crate::text::FontId;
use crate::texture::Texture2D;

thread_local! {
    static CURRENT: Cell<*mut Graphics> = const { Cell::new(ptr::null_mut()) };
}

pub(crate) struct CurrentGuard;

pub(crate) fn enter(graphics: &mut Graphics) -> CurrentGuard {
    CURRENT.with(|slot| slot.set(graphics as *mut Graphics));
    CurrentGuard
}

impl Drop for CurrentGuard {
    fn drop(&mut self) {
        CURRENT.with(|slot| slot.set(ptr::null_mut()));
    }
}

#[inline]
fn with<R>(fallback: R, f: impl FnOnce(&mut Graphics) -> R) -> R {
    CURRENT.with(|slot| {
        let ptr = slot.get();
        if ptr.is_null() {
            fallback
        } else {
            // SAFETY: the pointer is set only around a frame callback on this
            // thread, and global helpers are only meant to be called from it.
            unsafe { f(&mut *ptr) }
        }
    })
}

/// Runs `f` with the active [`Graphics`] while inside a frame callback.
///
/// Panics when called outside a frame; use [`with_graphics`] for a fallible
/// variant.
fn current<R>(f: impl FnOnce(&mut Graphics) -> R) -> R {
    with_graphics(f).expect("[cici] global API called outside a cici frame")
}

fn result<T>(f: impl FnOnce(&mut Graphics) -> crate::Result<T>) -> crate::Result<T> {
    with(
        Err(crate::msg("[cici] global API called outside a cici frame")),
        f,
    )
}

/// Runs `f` with the active [`Graphics`] while inside a frame callback.
///
/// Returns `None` when called outside `run` / `run_with` / `run_state` /
/// `run_state_with` or their Android counterparts. Use this escape hatch for
/// advanced APIs that are not exposed as free functions.
pub fn with_graphics<R>(f: impl FnOnce(&mut Graphics) -> R) -> Option<R> {
    CURRENT.with(|slot| {
        let ptr = slot.get();
        if ptr.is_null() {
            None
        } else {
            // SAFETY: see `with`.
            Some(unsafe { f(&mut *ptr) })
        }
    })
}

pub fn screen_width() -> f32 {
    with(0.0, |g| g.screen_width())
}

pub fn screen_height() -> f32 {
    with(0.0, |g| g.screen_height())
}

pub fn screen_size() -> Vec2 {
    with(Vec2::ZERO, |g| g.screen_size())
}

pub fn dpi_scale() -> f32 {
    with(1.0, |g| g.dpi_scale())
}

pub fn set_title(title: &str) {
    with((), |g| g.set_title(title));
}

pub fn dt() -> f32 {
    with(0.0, |g| g.dt())
}

pub fn elapsed() -> f32 {
    with(0.0, |g| g.elapsed())
}

pub fn time() -> f32 {
    with(0.0, |g| g.time())
}

pub fn frame_count() -> u64 {
    with(0, |g| g.frame_count())
}

pub fn fps() -> f32 {
    with(0.0, |g| g.fps())
}

pub fn draw_calls() -> u32 {
    with(0, |g| g.draw_calls())
}

pub fn batch_count() -> u32 {
    with(0, |g| g.batch_count())
}

pub fn instance_count() -> u32 {
    with(0, |g| g.instance_count())
}

pub fn backend_name() -> &'static str {
    with("", |g| g.backend_name())
}

pub fn adapter_name() -> String {
    with(String::new(), |g| g.adapter_name().to_string())
}

pub fn clear(color: Color) {
    with((), |g| g.clear(color));
}

pub fn clear_background(color: Color) {
    with((), |g| g.clear_background(color));
}

pub fn set_camera(camera: Camera2D) {
    with((), |g| g.set_camera(camera));
}

pub fn set_camera_3d(camera: crate::Camera3D) {
    with((), |g| g.set_camera_3d(camera));
}

pub fn camera_3d() -> Option<crate::Camera3D> {
    with(None, |g| g.camera_3d().copied())
}

pub fn set_default_camera() {
    with((), |g| g.set_default_camera());
}

pub fn camera() -> Option<Camera2D> {
    with(None, |g| g.camera().cloned())
}

pub fn mouse_position() -> Vec2 {
    with(Vec2::ZERO, |g| g.mouse_position())
}

pub fn mouse_x() -> f32 {
    with(0.0, |g| g.mouse_x())
}

pub fn mouse_y() -> f32 {
    with(0.0, |g| g.mouse_y())
}

pub fn mouse_wheel() -> Vec2 {
    with(Vec2::ZERO, |g| g.mouse_wheel())
}

pub fn is_key_down(key: Key) -> bool {
    with(false, |g| g.is_key_down(key))
}

pub fn is_key_pressed(key: Key) -> bool {
    with(false, |g| g.is_key_pressed(key))
}

pub fn is_key_released(key: Key) -> bool {
    with(false, |g| g.is_key_released(key))
}

pub fn is_mouse_button_down(button: MouseButton) -> bool {
    with(false, |g| g.is_mouse_button_down(button))
}

pub fn is_mouse_button_pressed(button: MouseButton) -> bool {
    with(false, |g| g.is_mouse_button_pressed(button))
}

pub fn is_mouse_button_released(button: MouseButton) -> bool {
    with(false, |g| g.is_mouse_button_released(button))
}

pub fn typed_text() -> String {
    with(String::new(), |g| g.typed_text().to_string())
}

pub fn with_input<R>(f: impl FnOnce(&crate::InputState) -> R) -> Option<R> {
    with_graphics(|g| f(g.input()))
}

pub fn super_down() -> bool {
    with(false, |g| g.input().super_down())
}

pub fn keys_down() -> Vec<Key> {
    with(Vec::new(), |g| g.input().keys_down().collect())
}

pub fn keys_pressed() -> Vec<Key> {
    with(Vec::new(), |g| g.input().keys_pressed().collect())
}

pub fn last_key_pressed() -> Option<Key> {
    with(None, |g| g.input().last_key_pressed())
}

pub fn touches() -> Vec<crate::input::Touch> {
    with(Vec::new(), |g| g.input().touches().to_vec())
}

pub fn touch_position(id: u64) -> Option<Vec2> {
    with(None, |g| g.input().touch_position(id))
}

pub fn shift_down() -> bool {
    with(false, |g| g.shift_down())
}

pub fn ctrl_down() -> bool {
    with(false, |g| g.ctrl_down())
}

pub fn alt_down() -> bool {
    with(false, |g| g.alt_down())
}

pub fn draw_rectangle(x: f32, y: f32, w: f32, h: f32, color: Color) {
    with((), |g| g.draw_rectangle(x, y, w, h, color));
}

pub fn draw_rect(rect: Rect, color: Color) {
    with((), |g| g.draw_rect(rect, color));
}

pub fn draw_rectangle_lines(x: f32, y: f32, w: f32, h: f32, thickness: f32, color: Color) {
    with((), |g| g.draw_rectangle_lines(x, y, w, h, thickness, color));
}

pub fn draw_rounded_rectangle(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    color: Color,
) {
    with((), |g| g.draw_rounded_rectangle(x, y, w, h, radius, color));
}

pub fn draw_rounded_rectangle_lines(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    thickness: f32,
    color: Color,
) {
    with((), |g| {
        g.draw_rounded_rectangle_lines(x, y, w, h, radius, thickness, color)
    });
}

pub fn draw_rectangle_rotated(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rotation: f32,
    color: Color,
) {
    with((), |g| g.draw_rectangle_rotated(x, y, w, h, rotation, color));
}

pub fn draw_rounded_rectangle_rotated(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    rotation: f32,
    color: Color,
) {
    with((), |g| {
        g.draw_rounded_rectangle_rotated(x, y, w, h, radius, rotation, color)
    });
}

pub fn draw_circle(x: f32, y: f32, radius: f32, color: Color) {
    with((), |g| g.draw_circle(x, y, radius, color));
}

pub fn draw_circle_lines(x: f32, y: f32, radius: f32, thickness: f32, color: Color) {
    with((), |g| g.draw_circle_lines(x, y, radius, thickness, color));
}

pub fn draw_ellipse(x: f32, y: f32, rx: f32, ry: f32, color: Color) {
    with((), |g| g.draw_ellipse(x, y, rx, ry, color));
}

pub fn draw_ellipse_lines(
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
    thickness: f32,
    color: Color,
) {
    with((), |g| {
        g.draw_ellipse_lines(x, y, rx, ry, thickness, color)
    });
}

pub fn draw_arc(
    center: Vec2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: u32,
    thickness: f32,
    color: Color,
) {
    with((), |g| {
        g.draw_arc(
            center,
            radius,
            start_angle,
            end_angle,
            segments,
            thickness,
            color,
        )
    });
}

pub fn draw_ring(center: Vec2, radius: f32, thickness: f32, color: Color) {
    with((), |g| g.draw_ring(center, radius, thickness, color));
}

pub fn draw_polyline(points: &[Vec2], thickness: f32, color: Color) {
    with((), |g| g.draw_polyline(points, thickness, color));
}

pub fn set_scissor(x: f32, y: f32, w: f32, h: f32) {
    with((), |g| g.set_scissor(x, y, w, h));
}

pub fn clear_scissor() {
    with((), |g| g.clear_scissor());
}

pub fn set_viewport(x: f32, y: f32, w: f32, h: f32) {
    with((), |g| g.set_viewport(x, y, w, h));
}

pub fn clear_viewport() {
    with((), |g| g.clear_viewport());
}

pub fn draw_line(x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, color: Color) {
    with((), |g| g.draw_line(x1, y1, x2, y2, thickness, color));
}

pub fn draw_triangle(a: Vec2, b: Vec2, c: Vec2, color: Color) {
    with((), |g| g.draw_triangle(a, b, c, color));
}

pub fn draw_triangle_lines(a: Vec2, b: Vec2, c: Vec2, thickness: f32, color: Color) {
    with((), |g| g.draw_triangle_lines(a, b, c, thickness, color));
}

pub fn draw_polygon(points: &[Vec2], color: Color) {
    with((), |g| g.draw_polygon(points, color));
}

pub fn draw_polygon_lines(points: &[Vec2], thickness: f32, color: Color) {
    with((), |g| g.draw_polygon_lines(points, thickness, color));
}

pub fn draw_line_3d(start: crate::Vec3, end: crate::Vec3, color: Color) {
    with((), |g| g.draw_line_3d(start, end, color));
}

pub fn draw_triangle_3d(a: crate::Vec3, b: crate::Vec3, c: crate::Vec3, color: Color) {
    with((), |g| g.draw_triangle_3d(a, b, c, color));
}

pub fn draw_cube(center: crate::Vec3, size: crate::Vec3, color: Color) {
    with((), |g| g.draw_cube(center, size, color));
}

pub fn draw_cube_wires(center: crate::Vec3, size: crate::Vec3, color: Color) {
    with((), |g| g.draw_cube_wires(center, size, color));
}

pub fn draw_sphere(center: crate::Vec3, radius: f32, color: Color) {
    with((), |g| g.draw_sphere(center, radius, color));
}

pub fn draw_plane(center: crate::Vec3, size: Vec2, color: Color) {
    with((), |g| g.draw_plane(center, size, color));
}

pub fn draw_model(model: &crate::Model, position: crate::Vec3, scale: f32, color: Color) {
    with((), |g| g.draw_model(model, position, scale, color));
}

pub fn draw_model_textured(
    model: &crate::Model,
    position: crate::Vec3,
    scale: f32,
    texture: &Texture2D,
    color: Color,
) {
    with((), |g| g.draw_model_textured(model, position, scale, texture, color));
}

#[cfg(not(target_family = "wasm"))]
pub fn load_model(path: impl AsRef<Path>) -> crate::Result<crate::Model> {
    crate::Model::load(path)
}

pub fn load_model_from_bytes(bytes: &[u8]) -> crate::Result<crate::Model> {
    let text = std::str::from_utf8(bytes)
        .map_err(|err| crate::msg(format!("model is not utf-8: {err}")))?;
    crate::Model::from_obj(text)
}

pub fn draw_text(text: &str, x: f32, y: f32, size: f32, color: Color) {
    with((), |g| g.draw_text(text, x, y, size, color));
}

pub fn draw_text_ex(text: &str, x: f32, y: f32, params: TextParams) {
    with((), |g| g.draw_text_ex(text, x, y, params));
}

pub fn draw_texture(texture: &Texture2D, x: f32, y: f32, color: Color) {
    with((), |g| g.draw_texture(texture, x, y, color));
}

pub fn draw_texture_ex(
    texture: &Texture2D,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rotation: f32,
    color: Color,
) {
    with((), |g| g.draw_texture_ex(texture, x, y, w, h, rotation, color));
}

pub fn draw_texture_rect(texture: &Texture2D, dest: Rect, source: Rect, color: Color) {
    with((), |g| g.draw_texture_rect(texture, dest, source, color));
}

pub fn draw_texture_params(
    texture: &Texture2D,
    x: f32,
    y: f32,
    color: Color,
    params: crate::texture::DrawTextureParams,
) {
    with((), |g| g.draw_texture_params(texture, x, y, color, params));
}

pub fn measure_text(text: &str, size: f32) -> TextMeasure {
    with(TextMeasure::default(), |g| g.measure_text(text, size))
}

pub fn measure_text_ex(text: &str, size: f32, font: FontId) -> TextMeasure {
    with(TextMeasure::default(), |g| g.measure_text_ex(text, size, font))
}

pub fn window() -> Arc<Window> {
    current(|g| g.window_arc())
}

pub fn set_window_size(width: f32, height: f32) {
    let _ = window().request_inner_size(LogicalSize::new(width, height));
}

pub fn set_window_position(x: i32, y: i32) {
    window().set_outer_position(PhysicalPosition::new(x, y));
}

pub fn set_cursor_visible(visible: bool) {
    window().set_cursor_visible(visible);
}

pub fn set_cursor_grab(locked: bool) {
    let window = window();
    if locked {
        if window.set_cursor_grab(CursorGrabMode::Locked).is_err() {
            let _ = window.set_cursor_grab(CursorGrabMode::Confined);
        }
    } else {
        let _ = window.set_cursor_grab(CursorGrabMode::None);
    }
}

pub fn set_cursor_icon(icon: CursorIcon) {
    window().set_cursor(icon);
}

pub fn set_min_inner_size(width: f32, height: f32) {
    window().set_min_inner_size(Some(LogicalSize::new(width, height)));
}

pub fn set_max_inner_size(width: f32, height: f32) {
    window().set_max_inner_size(Some(LogicalSize::new(width, height)));
}

pub fn set_resizable(resizable: bool) {
    window().set_resizable(resizable);
}

pub fn set_decorations(decorations: bool) {
    window().set_decorations(decorations);
}

pub fn set_always_on_top(always_on_top: bool) {
    window().set_window_level(if always_on_top {
        WindowLevel::AlwaysOnTop
    } else {
        WindowLevel::Normal
    });
}

pub fn set_pixel_perfect(enabled: bool) {
    with((), |g| g.set_pixel_perfect(enabled));
}

pub fn pixel_perfect() -> bool {
    with(false, |g| g.pixel_perfect())
}

pub fn current_monitor() -> Option<winit::monitor::MonitorHandle> {
    window().current_monitor()
}

pub fn available_monitors() -> Vec<winit::monitor::MonitorHandle> {
    window().available_monitors().collect()
}

pub fn dropped_files() -> Vec<std::path::PathBuf> {
    with(Vec::new(), |g| g.input().dropped_files().to_vec())
}

pub fn hovered_file() -> Option<std::path::PathBuf> {
    with(None, |g| g.input().hovered_file().map(|path| path.to_path_buf()))
}

pub fn set_window_icon(image: &Image) -> crate::Result<()> {
    let icon = Icon::from_rgba(
        image.as_rgba8().to_vec(),
        image.width(),
        image.height(),
    )
    .map_err(|err| crate::msg(format!("invalid window icon: {err}")))?;
    window().set_window_icon(Some(icon));
    Ok(())
}

pub fn request_quit() {
    with((), |g| g.request_quit());
}

pub fn quit_requested() -> bool {
    with(false, |g| g.quit_requested())
}

pub fn set_fullscreen(fullscreen: bool) {
    current(|g| {
        let target = if fullscreen {
            Some(Fullscreen::Borderless(None))
        } else {
            None
        };
        g.window().set_fullscreen(target);
    });
}

pub fn wgpu_device() -> wgpu::Device {
    current(|g| g.wgpu_device().clone())
}

pub fn wgpu_queue() -> wgpu::Queue {
    current(|g| g.wgpu_queue().clone())
}

pub fn surface_format() -> wgpu::TextureFormat {
    current(|g| g.surface_format())
}

pub fn texture_from_wgpu(texture: wgpu::Texture) -> Texture2D {
    current(|g| g.texture_from_wgpu(texture))
}

pub fn texture_from_image(image: &Image) -> Texture2D {
    current(|g| g.create_texture(image.width(), image.height(), image.as_rgba8()))
}

pub fn render_target(width: u32, height: u32) -> crate::RenderTarget {
    current(|g| g.create_render_target(width, height))
}

pub fn set_render_target(target: &crate::RenderTarget) {
    with((), |g| g.set_render_target(Some(target)));
}

pub fn clear_render_target() {
    with((), |g| g.clear_render_target());
}

pub fn read_texture(texture: &Texture2D) -> crate::Result<Image> {
    with(
        Err(crate::msg(
            "[cici] read_texture called outside a cici frame",
        )),
        |g| g.read_texture(texture),
    )
}

pub fn get_screen_data() -> crate::Result<Image> {
    with(
        Err(crate::msg(
            "[cici] get_screen_data called outside a cici frame",
        )),
        |g| g.get_screen_data(),
    )
}

pub fn on_render_pass<F>(callback: F)
where
    F: FnOnce(
            &wgpu::Device,
            &wgpu::Queue,
            &wgpu::TextureView,
            &mut wgpu::CommandEncoder,
        ) + 'static,
{
    with((), |g| g.on_render_pass(callback));
}

pub fn set_material(material: &crate::Material) {
    with((), |g| g.set_material(Some(material)));
}

pub fn clear_material() {
    with((), |g| g.clear_material());
}

pub fn material() -> Option<crate::Material> {
    with(None, |g| g.material().cloned())
}

#[cfg(not(target_family = "wasm"))]
pub fn load_texture(path: impl AsRef<Path>) -> crate::Result<Texture2D> {
    result(|g| g.load_texture(path))
}

pub fn load_texture_from_bytes(bytes: &[u8]) -> crate::Result<Texture2D> {
    result(|g| g.load_texture_from_bytes(bytes))
}

pub fn create_texture(width: u32, height: u32, data: &[u8]) -> Texture2D {
    current(|g| g.create_texture(width, height, data))
}

pub fn generate_texture<F>(width: u32, height: u32, pixel: F) -> Texture2D
where
    F: FnMut(u32, u32) -> Color,
{
    current(|g| g.generate_texture(width, height, pixel))
}

#[cfg(not(target_family = "wasm"))]
pub fn load_font(path: impl AsRef<Path>) -> crate::Result<FontId> {
    result(|g| g.load_font(path))
}

pub fn load_font_from_bytes(bytes: Vec<u8>) -> crate::Result<FontId> {
    result(|g| g.load_font_from_bytes(bytes))
}

pub fn set_default_font(font: FontId) {
    with((), |g| g.set_default_font(font));
}

pub fn default_font() -> Option<FontId> {
    with(None, |g| g.default_font())
}

pub fn with_audio<R>(f: impl FnOnce(&mut Audio) -> R) -> Option<R> {
    with_graphics(|g| g.audio().map(f)).flatten()
}

#[cfg(not(target_family = "wasm"))]
pub fn load_sound(path: impl AsRef<Path>) -> crate::Result<Sound> {
    result(|g| g.load_sound(path))
}

pub fn load_sound_from_bytes(bytes: &[u8]) -> crate::Result<Sound> {
    result(|g| g.load_sound_from_bytes(bytes))
}

#[cfg(not(target_family = "wasm"))]
pub fn load_music(path: impl AsRef<Path>) -> crate::Result<Music> {
    result(|g| g.load_music(path))
}

pub fn load_music_from_bytes(bytes: &[u8]) -> crate::Result<Music> {
    result(|g| g.load_music_from_bytes(bytes))
}

#[cfg(not(target_family = "wasm"))]
pub fn load_music_with(
    path: impl AsRef<Path>,
    params: MusicParams,
) -> crate::Result<Music> {
    result(|g| g.load_music_with(path, params))
}

pub fn load_music_from_bytes_with(
    bytes: &[u8],
    params: MusicParams,
) -> crate::Result<Music> {
    result(|g| g.load_music_from_bytes_with(bytes, params))
}

pub async fn load_texture_async(path: impl AsRef<Path>) -> crate::Result<Texture2D> {
    let bytes = crate::path::load_file_async(path).await?;
    load_texture_from_bytes(&bytes)
}

pub async fn load_font_async(path: impl AsRef<Path>) -> crate::Result<FontId> {
    let bytes = crate::path::load_file_async(path).await?;
    load_font_from_bytes(bytes)
}

pub async fn load_sound_async(path: impl AsRef<Path>) -> crate::Result<Sound> {
    let bytes = crate::path::load_file_async(path).await?;
    load_sound_from_bytes(&bytes)
}

pub async fn load_music_async(path: impl AsRef<Path>) -> crate::Result<Music> {
    let bytes = crate::path::load_file_async(path).await?;
    load_music_from_bytes(&bytes)
}
