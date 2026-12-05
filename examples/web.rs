#[cfg(target_family = "wasm")]
use cici::*;
#[cfg(target_family = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(target_family = "wasm")]
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();

    let config = Config::default()
        .with_title("cici :: webgpu")
        .with_size(960, 640);

    cici::run_with(config, || {
        let width = screen_width();
        let height = screen_height();
        let t = elapsed();

        clear(hex(0x0b1020));

        for i in 0..=20 {
            let x = i as f32 / 20.0 * width;
            draw_line(x, 0.0, x, height, 1.0, hex(0x16233a));
        }

        let x = width * 0.5 + (t * 2.0).cos() * 180.0;
        let y = height * 0.5 + (t * 2.0).sin() * 110.0;
        draw_circle(x, y, 46.0, ORANGE);
        draw_circle_lines(x, y, 58.0, 2.0, WHITE.with_alpha(0.35));

        draw_text("cici on WebGPU", 28.0, 28.0, 42.0, WHITE);
        let info = format!(
            "{} fps    {}x{}    backend: {}",
            fps(),
            width as u32,
            height as u32,
            backend_name()
        );
        draw_text(&info, 30.0, 84.0, 20.0, SKYBLUE);
        draw_text(
            &format!("adapter: {}", adapter_name()),
            30.0,
            height - 68.0,
            18.0,
            GRAY,
        );
        draw_text(
            "rendered with wgpu -> browser WebGPU",
            30.0,
            height - 44.0,
            18.0,
            GRAY,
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
