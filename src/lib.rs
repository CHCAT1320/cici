//! # cici
//!
//! A small, fast and easy-to-use game library for Rust.
//!
//! `cici` renders every 2D primitive (rectangles, rounded rectangles, circles,
//! lines, triangles, textures and text) through a single instanced draw pipeline
//! built on top of [`wgpu`], and plays low-latency audio through
//! [`sasa`](https://github.com/Mivik/sasa). The same code runs on **Vulkan**,
//! **OpenGL/GLES**, **DirectX 12**, **Metal** and browser **WebGPU**, and the
//! backend can be selected with [`Backend`].
//!
//! ## Quick start
//!
//! ```no_run
//! use cici::*;
//!
//! fn main() {
//!     cici::run(|| {
//!         clear_background(hex(0x101820));
//!
//!         let t = elapsed();
//!         let x = screen_width() * 0.5 + t.cos() * 160.0;
//!         let y = screen_height() * 0.5 + t.sin() * 100.0;
//!
//!         draw_circle(x, y, 48.0, ORANGE);
//!         draw_text("Hello, cici!", 24.0, 64.0, 48.0, WHITE);
//!     });
//! }
//! ```
//!
//! [`run`] uses [`Config::default`]. Use [`run_with`] / [`run_state_with`]
//! when you need a custom title, size, backend or instance budget.
//!
//! Drawing inside `run` / `run_with` / `run_state` / `run_state_with` uses
//! free functions such as [`draw_rectangle`], [`draw_circle`], [`draw_text`],
//! [`screen_width`] and [`is_key_down`]. When you need the full [`Graphics`]
//! API (for example audio, textures or custom fonts), use [`run_graphics`] /
//! [`run_graphics_with`] / [`run_state_graphics`] /
//! [`run_state_graphics_with`].
//!
//! ## Audio
//!
//! [`Graphics::audio`] lazily starts a [sasa](https://github.com/Mivik/sasa)
//! mixer (cpal backend). Load clips with `load_sound_from_bytes` /
//! `load_music_from_bytes` (or the path-based `load_sound` / `load_music` on
//! desktop) and control playback with [`Sound::play_volume`] and [`Music`]
//! (`play`, `pause`, `fade_in`, `fade_out`, `seek`, `set_low_pass`).
//! WAV/MP3/AAC/FLAC/OGG decoding is handled by symphonia. The mixer starts on
//! first use; on the web, browsers require a user gesture before audio can
//! begin playing.
//!
//! Set the backend explicitly with
//! `Config::default().with_backend(Backend::Vulkan)` or
//! `Backend::OpenGl`, or override it at runtime with the `CICI_BACKEND`
//! environment variable (`auto`, `vulkan`, `opengl`, `dx12`, `metal`).
//!
//! Anti-aliasing is configurable with
//! `Config::default().with_antialiasing(AntiAliasing::Msaa4)`; the variants
//! are [`AntiAliasing::None`], [`AntiAliasing::Sdf`] (default) and
//! [`AntiAliasing::Msaa4`].
//!
//! Beyond the core 2D API, cici provides [`Image`] pixel access and PNG
//! export, per-texture [`FilterMode`] / [`WrapMode`], [`DrawTextureParams`]
//! (flip/pivot), [`RenderTarget`] offscreen rendering, an immediate-mode
//! [`ui`] module, [`Camera3D`] primitives, [`coroutine`] tasks, [`date`]
//! helpers and a desktop [`network`] module. Use [`on_render_pass`] to add
//! custom wgpu pipelines, or [`Material`] for a custom fragment shader inside
//! the batched 2D pipeline. The [`main`] attribute starts an async main loop.
//!
//! ## Web / WebGPU
//!
//! The same renderer targets the browser. Build for
//! `wasm32-unknown-unknown` and run it through `wasm-bindgen` (or
//! `wasm-pack`). `Backend::Auto` prefers browser WebGPU and falls back to
//! WebGL (`Backend::OpenGl`). See `examples/web.rs` and `web/index.html`.
//!
//! Time is handled via `web-time`, initialization is asynchronous, and a font
//! is embedded, so `run`/`run_state` work unchanged inside a
//! `#[wasm_bindgen(start)]` entry point.
//!
//! ## Platforms
//!
//! | Platform | Backends | Status |
//! |----------|----------|--------|
//! | Windows | DirectX 12 / Vulkan / OpenGL | verified |
//! | Linux | Vulkan / OpenGL (X11 / Wayland) | supported |
//! | macOS | Metal | supported |
//! | Browser (wasm32) | WebGPU, WebGL fallback | compiles, needs wasm-bindgen |
//! | Android | Vulkan / OpenGL ES | compiles, use `run_android` |
//! | iOS | Metal | staticlib entry, see below |
//!
//! Android and iOS reuse the same winit + wgpu renderer but need their own OS
//! entry points:
//!
//! - **Android**: enable the `android-native-activity` winit feature (already
//!   on) and export `android_main` from a `cdylib`, calling
//!   `run_android` / `run_state_android` with the received `AndroidApp`.
//! - **iOS**: build a `staticlib`, export a C entry (winit's
//!   `start_winit_app` pattern) and call [`run`] / [`run_state`] from it.
//!
//! GPU resources are dropped on suspend and recreated on resume, so backgrounding
//! the app is safe.

#[cfg(not(target_family = "wasm"))]
mod app;
mod api;
mod atlas;
mod audio;
mod camera;
mod camera3d;
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
pub mod clipboard;
mod color;
mod config;
pub mod coroutine;
pub mod date;
mod events;
mod graphics;
mod image;
mod input;
mod logging;
mod material;
mod math;
mod model;
#[cfg(not(target_family = "wasm"))]
pub mod network;
mod path;
mod renderer;
pub mod shader;
mod text;
mod texture;
pub mod ui;
#[cfg(target_family = "wasm")]
mod web;

#[cfg(not(target_family = "wasm"))]
pub use app::{
    run, run_graphics, run_graphics_with, run_state, run_state_graphics,
    run_state_graphics_with, run_state_with, run_with,
};
#[cfg(target_os = "android")]
pub use app::{run_android, run_android_graphics, run_state_android, run_state_android_graphics};
pub use api::*;
pub use atlas::{AtlasBuilder, TextureAtlas};
pub use audio::{master_volume, set_master_volume, Audio, Music, MusicParams, Sound};
pub use camera::Camera2D;
pub use camera3d::Camera3D;
pub use color::*;
pub use config::{AntiAliasing, Backend, Config};
pub use graphics::{Graphics, TextMeasure, TextParams, Time};
pub use image::Image;
pub use input::{InputState, Key, MouseButton, Touch, TouchPhase};
pub use math::{vec2, vec3, Rect, Vec2, Vec3};
pub use material::Material;
pub use model::{Model, ModelTriangle};
#[cfg(not(target_family = "wasm"))]
pub use path::{load_file, load_string};
pub use path::{load_file_async, load_string_async, set_pc_assets_folder};
pub use text::FontId;
pub use texture::{DrawTextureParams, FilterMode, RenderTarget, Texture2D, WrapMode};
#[cfg(target_family = "wasm")]
pub use web::{
    run, run_graphics, run_graphics_with, run_state, run_state_graphics,
    run_state_graphics_with, run_state_with, run_with,
};
pub use wgpu;
pub use winit;
pub use cici_macros::main;
pub use coroutine::next_frame;

pub type Error = Box<dyn std::error::Error + Send + Sync + 'static>;
pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn msg(message: impl Into<String>) -> Error {
    std::io::Error::new(std::io::ErrorKind::Other, message.into()).into()
}
