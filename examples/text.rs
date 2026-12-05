use cici::*;

fn main() {
    let config = Config::default()
        .with_title("cici :: text")
        .with_size(1000, 760);

    cici::run_state(config, String::new(), |typed, g| {
        let w = g.screen_width();
        let h = g.screen_height();
        let t = g.elapsed();

        g.clear(Color::from_hex(0x0b1020));

        g.draw_text(
            "The quick brown fox jumps over the lazy dog",
            40.0,
            40.0,
            42.0,
            Color::WHITE,
        );
        g.draw_text(
            "Multi-line text\nis supported out of the box.\nTabs\tare expanded, too.",
            40.0,
            120.0,
            26.0,
            Color::SKYBLUE,
        );

        for i in 0..6 {
            let size = 18.0 + i as f32 * 8.0;
            let label = format!("font size {size:.0}");
            g.draw_text(
                &label,
                40.0,
                260.0 + i as f32 * 34.0,
                size,
                Color::from_hex(0xb0c4de),
            );
        }

        let measured = g.measure_text("Measured text", 32.0);
        g.draw_rectangle_lines(
            620.0,
            120.0,
            measured.width,
            measured.height,
            1.0,
            Color::from_hex(0x3355aa),
        );
        g.draw_text("Measured text", 620.0, 120.0, 32.0, Color::WHITE);

        let pulse = 0.5 + 0.5 * (t * 2.0).sin();
        g.draw_rounded_rectangle(620.0, 210.0, 300.0, 70.0, 18.0, Color::from_hex(0x16233a));
        g.draw_text(
            "smooth, antialiased",
            640.0,
            228.0,
            30.0,
            Color::LIME.with_alpha(0.4 + 0.6 * pulse),
        );

        for c in g.typed_text().chars() {
            typed.push(c);
        }
        if g.is_key_pressed(Key::Backspace) {
            typed.pop();
        }
        if g.is_key_pressed(Key::Enter) {
            typed.push('\n');
        }

        g.draw_text("type here:", 40.0, 500.0, 22.0, Color::GRAY);
        g.draw_rectangle(40.0, 534.0, w - 80.0, 150.0, Color::from_hex(0x121a2c));
        g.draw_rectangle_lines(40.0, 534.0, w - 80.0, 150.0, 1.0, Color::from_hex(0x24344f));
        g.draw_text(typed, 58.0, 552.0, 28.0, Color::LIME);

        let fps = g.fps();
        let footer = format!("{fps:.0} fps   |   drag a .ttf onto the binary path to use FontId");
        g.draw_text(&footer, 40.0, h - 40.0, 18.0, Color::GRAY);
    });
}
