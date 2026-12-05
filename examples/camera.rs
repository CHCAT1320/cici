use cici::*;

struct State {
    camera: Camera2D,
}

fn main() {
    let config = Config::default()
        .with_title("cici :: camera 2d")
        .with_size(1000, 700);

    let state = State {
        camera: Camera2D::new(Vec2::ZERO),
    };

    cici::run_state(config, state, |state, g| {
        let dt = g.dt().min(0.05);

        let mut pan = Vec2::ZERO;
        if g.is_key_down(Key::A) || g.is_key_down(Key::Left) {
            pan.x -= 1.0;
        }
        if g.is_key_down(Key::D) || g.is_key_down(Key::Right) {
            pan.x += 1.0;
        }
        if g.is_key_down(Key::W) || g.is_key_down(Key::Up) {
            pan.y -= 1.0;
        }
        if g.is_key_down(Key::S) || g.is_key_down(Key::Down) {
            pan.y += 1.0;
        }
        if pan.length_squared() > 0.0 {
            state.camera.target += pan.normalize() * 520.0 * dt / state.camera.zoom;
        }

        let wheel = g.mouse_wheel().y;
        if wheel != 0.0 {
            state.camera.zoom = (state.camera.zoom * (1.0 + wheel * 0.12)).clamp(0.2, 6.0);
        }
        if g.is_key_down(Key::Q) {
            state.camera.rotation += dt * 1.5;
        }
        if g.is_key_down(Key::E) {
            state.camera.rotation -= dt * 1.5;
        }

        g.clear(Color::from_hex(0x0a0f18));
        g.set_camera(state.camera);

        for i in -20..=20 {
            let x = i as f32 * 100.0;
            g.draw_line(x, -2200.0, x, 2200.0, 2.0, Color::from_hex(0x1a2740));
        }
        for j in -20..=20 {
            let y = j as f32 * 100.0;
            g.draw_line(-2200.0, y, 2200.0, y, 2.0, Color::from_hex(0x1a2740));
        }

        g.draw_circle(0.0, 0.0, 44.0, Color::ORANGE);
        g.draw_circle_lines(0.0, 0.0, 60.0, 3.0, Color::WHITE.with_alpha(0.3));
        g.draw_text("world origin", -66.0, 74.0, 22.0, Color::WHITE);

        for k in 0..10 {
            let angle = k as f32 * 0.55;
            let radius = 260.0 + k as f32 * 55.0;
            let p = Vec2::new(angle.cos() * radius, angle.sin() * radius);
            let size = 40.0 + k as f32 * 5.0;
            g.draw_rectangle_rotated(
                p.x - size * 0.5,
                p.y - size * 0.5,
                size,
                size,
                angle,
                Color::SKYBLUE.with_alpha(0.85),
            );
            g.draw_circle(p.x, p.y, 6.0, Color::GOLD);
        }

        g.set_default_camera();

        g.draw_rectangle(
            0.0,
            0.0,
            g.screen_width(),
            96.0,
            Color::BLACK.with_alpha(0.5),
        );
        g.draw_text("cici :: camera 2d", 24.0, 18.0, 32.0, Color::WHITE);
        let camera = state.camera;
        let info = format!(
            "WASD / arrows pan   wheel zoom {:.2}x   Q / E rotate {:.2} rad",
            camera.zoom, camera.rotation
        );
        g.draw_text(&info, 26.0, 60.0, 20.0, Color::LIGHTGRAY);
        let target = format!("target ({:.0}, {:.0})", camera.target.x, camera.target.y);
        g.draw_text(&target, 26.0, 110.0, 20.0, Color::SKYBLUE);
    });
}
