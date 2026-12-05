#[cfg(target_family = "wasm")]
use cici::{Color, Config};
#[cfg(target_family = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(target_family = "wasm")]
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();

    let config = Config::default()
        .with_title("cici :: webgpu")
        .with_size(960, 640);

    cici::run(config, |g| {
        let width = g.screen_width();
        let height = g.screen_height();
        let t = g.elapsed();

        g.clear(Color::from_hex(0x0b1020));

        for i in 0..=20 {
            let x = i as f32 / 20.0 * width;
            g.draw_line(x, 0.0, x, height, 1.0, Color::from_hex(0x16233a));
        }

        let x = width * 0.5 + (t * 2.0).cos() * 180.0;
        let y = height * 0.5 + (t * 2.0).sin() * 110.0;
        g.draw_circle(x, y, 46.0, Color::ORANGE);
        g.draw_circle_lines(x, y, 58.0, 2.0, Color::WHITE.with_alpha(0.35));

        g.draw_text("cici on WebGPU", 28.0, 28.0, 42.0, Color::WHITE);
        let info = format!(
            "{} fps    {}x{}    backend: {}",
            g.fps(),
            width as u32,
            height as u32,
            g.backend_name()
        );
        g.draw_text(&info, 30.0, 84.0, 20.0, Color::SKYBLUE);
        g.draw_text(
            &format!("adapter: {}", g.adapter_name()),
            30.0,
            height - 68.0,
            18.0,
            Color::GRAY,
        );
        g.draw_text(
            "rendered with wgpu -> browser WebGPU",
            30.0,
            height - 44.0,
            18.0,
            Color::GRAY,
        );
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    eprintln!(
        "This example targets the browser. Build it with:\n\
         cargo build --release --example web --target wasm32-unknown-unknown\n\
         wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/examples/web.wasm\n\
         then serve the web/ directory over HTTP."
    );
}
