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
//!     cici::run(Config::default(), |g| {
//!         g.clear(Color::from_hex(0x101820));
//!
//!         let t = g.elapsed();
//!         let x = g.screen_width() * 0.5 + t.cos() * 160.0;
//!         let y = g.screen_height() * 0.5 + t.sin() * 100.0;
//!
//!         g.draw_circle(x, y, 48.0, Color::ORANGE);
//!         g.draw_text("Hello, cici!", 24.0, 64.0, 48.0, Color::WHITE);
//!     });
//! }
//! ```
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
mod audio;
mod camera;
mod color;
mod config;
mod events;
mod graphics;
mod input;
mod logging;
mod math;
mod renderer;
mod text;
mod texture;
#[cfg(target_family = "wasm")]
mod web;

#[cfg(not(target_family = "wasm"))]
pub use app::{run, run_state};
#[cfg(target_os = "android")]
pub use app::{run_android, run_state_android};
pub use audio::{Audio, Music, MusicParams, Sound};
pub use camera::Camera2D;
pub use color::*;
pub use config::{Backend, Config};
pub use graphics::{Graphics, TextMeasure, TextParams, Time};
pub use input::{InputState, Key, MouseButton};
pub use math::{vec2, Rect, Vec2};
pub use text::FontId;
pub use texture::Texture2D;
#[cfg(target_family = "wasm")]
pub use web::{run, run_state};
pub use wgpu;

pub type Error = Box<dyn std::error::Error + Send + Sync + 'static>;
pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn msg(message: impl Into<String>) -> Error {
    std::io::Error::new(std::io::ErrorKind::Other, message.into()).into()
}
