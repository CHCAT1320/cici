use cici::*;

struct Ball {
    pos: Vec2,
    vel: Vec2,
    radius: f32,
    color: Color,
}

fn lcg(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) as f32 / 16_777_216.0
}

fn main() {
    let mut seed = 0x1234_5678u32;
    let palette = [
        Color::ORANGE,
        Color::SKYBLUE,
        Color::PINK,
        Color::LIME,
        Color::GOLD,
        Color::VIOLET,
    ];
    let balls: Vec<Ball> = (0..34)
        .map(|i| Ball {
            pos: Vec2::new(
                90.0 + (i % 7) as f32 * 128.0 + lcg(&mut seed) * 30.0,
                140.0 + (i / 7) as f32 * 110.0 + lcg(&mut seed) * 30.0,
            ),
            vel: Vec2::new(
                lcg(&mut seed) * 260.0 - 130.0,
                lcg(&mut seed) * 260.0 - 130.0,
            ),
            radius: 14.0 + lcg(&mut seed) * 22.0,
            color: palette[i % palette.len()],
        })
        .collect();

    let config = Config::default()
        .with_title("cici :: shapes")
        .with_size(1000, 720);

    cici::run_state(config, balls, |balls, g| {
        let w = g.screen_width();
        let h = g.screen_height();
        let dt = g.dt().min(0.05);
        let t = g.elapsed();
        let count = balls.len();

        g.clear(Color::from_hex(0x0d1117));

        for i in 0..=25 {
            let x = i as f32 / 25.0 * w;
            g.draw_line(x, 0.0, x, h, 1.0, Color::from_hex(0x161e2b));
        }
        for i in 0..=18 {
            let y = i as f32 / 18.0 * h;
            g.draw_line(0.0, y, w, y, 1.0, Color::from_hex(0x161e2b));
        }

        let cx = w * 0.5;
        let cy = h * 0.5;
        g.draw_rounded_rectangle_rotated(
            cx - 170.0,
            cy - 34.0,
            340.0,
            68.0,
            34.0,
            t * 0.6,
            Color::from_hex(0x141c2b),
        );
        g.draw_rounded_rectangle_lines(
            cx - 170.0,
            cy - 34.0,
            340.0,
            68.0,
            34.0,
            2.0,
            Color::from_hex(0x2b3a55),
        );

        let orbit = Vec2::new(cx + (t * 1.3).cos() * 260.0, cy + (t * 1.3).sin() * 170.0);
        g.draw_polygon(
            &[
                orbit + Vec2::new(0.0, -30.0),
                orbit + Vec2::new(26.0, 20.0),
                orbit + Vec2::new(-26.0, 20.0),
            ],
            Color::GOLD,
        );

        for ball in balls.iter_mut() {
            ball.pos += ball.vel * dt;

            if ball.pos.x - ball.radius < 0.0 {
                ball.pos.x = ball.radius;
                ball.vel.x = ball.vel.x.abs();
            } else if ball.pos.x + ball.radius > w {
                ball.pos.x = w - ball.radius;
                ball.vel.x = -ball.vel.x.abs();
            }
            if ball.pos.y - ball.radius < 0.0 {
                ball.pos.y = ball.radius;
                ball.vel.y = ball.vel.y.abs();
            } else if ball.pos.y + ball.radius > h {
                ball.pos.y = h - ball.radius;
                ball.vel.y = -ball.vel.y.abs();
            }

            g.draw_circle(ball.pos.x, ball.pos.y, ball.radius, ball.color);
            g.draw_circle_lines(
                ball.pos.x,
                ball.pos.y,
                ball.radius + 5.0,
                1.5,
                Color::WHITE.with_alpha(0.22),
            );
        }

        let fps = g.fps();
        let info = format!("{fps:.0} fps    {count} balls    draw calls are batched on the GPU");
        g.draw_text("cici :: shapes", 26.0, 22.0, 40.0, Color::WHITE);
        g.draw_text(&info, 28.0, 72.0, 20.0, Color::LIGHTGRAY);
        g.draw_text(
            "rects / rounded rects / circles / lines / polygons / rotation",
            28.0,
            h - 34.0,
            18.0,
            Color::GRAY,
        );
    });
}
