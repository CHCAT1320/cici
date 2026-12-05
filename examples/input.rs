use cici::*;

struct Player {
    pos: Vec2,
    speed: f32,
}

fn main() {
    let config = Config::default()
        .with_title("cici :: input")
        .with_size(1000, 700);

    let player = Player {
        pos: Vec2::new(500.0, 350.0),
        speed: 340.0,
    };

    cici::run_state_with(config, player, |player| {
        let w = screen_width();
        let h = screen_height();
        let dt = dt().min(0.05);

        clear(hex(0x0a0f18));

        for i in 0..=20 {
            let x = i as f32 / 20.0 * w;
            draw_line(x, 0.0, x, h, 1.0, hex(0x142033));
        }
        for i in 0..=14 {
            let y = i as f32 / 14.0 * h;
            draw_line(0.0, y, w, y, 1.0, hex(0x142033));
        }

        let mut direction = Vec2::ZERO;
        if is_key_down(Key::A) || is_key_down(Key::Left) {
            direction.x -= 1.0;
        }
        if is_key_down(Key::D) || is_key_down(Key::Right) {
            direction.x += 1.0;
        }
        if is_key_down(Key::W) || is_key_down(Key::Up) {
            direction.y -= 1.0;
        }
        if is_key_down(Key::S) || is_key_down(Key::Down) {
            direction.y += 1.0;
        }
        if direction.length_squared() > 0.0 {
            player.pos += direction.normalize() * player.speed * dt;
        }
        player.pos.x = player.pos.x.clamp(24.0, w - 24.0);
        player.pos.y = player.pos.y.clamp(24.0, h - 24.0);

        let mouse = mouse_position();
        if is_mouse_button_down(MouseButton::Left) {
            draw_line(
                player.pos.x,
                player.pos.y,
                mouse.x,
                mouse.y,
                2.0,
                hex(0x2f4e7d),
            );
        }

        let pulse = 0.5 + 0.5 * (elapsed() * 4.0).sin();
        draw_circle(player.pos.x, player.pos.y, 20.0, SKYBLUE);
        draw_circle_lines(
            player.pos.x,
            player.pos.y,
            28.0 + pulse * 4.0,
            2.0,
            WHITE.with_alpha(0.35),
        );

        draw_circle_lines(mouse.x, mouse.y, 14.0, 2.0, LIME);
        draw_circle(mouse.x, mouse.y, 4.0, GREEN);

        let wheel = mouse_wheel();
        let status = format!(
            "WASD / arrows to move    mouse: ({:.0}, {:.0})    wheel: ({:.1}, {:.1})",
            mouse.x, mouse.y, wheel.x, wheel.y
        );
        let held = format!(
            "shift={} ctrl={} alt={} left={} right={}",
            shift_down(),
            ctrl_down(),
            alt_down(),
            is_mouse_button_down(MouseButton::Left),
            is_mouse_button_down(MouseButton::Right),
        );

        draw_text("cici :: input", 26.0, 20.0, 38.0, WHITE);
        draw_text(&status, 28.0, 70.0, 20.0, LIGHTGRAY);
        draw_text(&held, 28.0, 100.0, 18.0, GRAY);
    });
}
