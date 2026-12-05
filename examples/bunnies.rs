use cici::*;

const COUNT: usize = 15_000;

struct Sprite {
    pos: Vec2,
    vel: Vec2,
    scale: f32,
    tint: Color,
}

fn lcg(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) as f32 / 16_777_216.0
}

fn ellipse(x: f32, y: f32, cx: f32, cy: f32, rx: f32, ry: f32) -> f32 {
    let dx = (x - cx) / rx;
    let dy = (y - cy) / ry;
    let d = (dx * dx + dy * dy).sqrt();
    ((1.0 - d) / 0.18).clamp(0.0, 1.0)
}

fn make_sprite(g: &mut Graphics) -> Texture2D {
    g.generate_texture(32, 32, |x, y| {
        let px = x as f32 + 0.5;
        let py = y as f32 + 0.5;
        let body = ellipse(px, py, 16.0, 20.0, 10.0, 8.5);
        let head = ellipse(px, py, 16.0, 12.0, 6.0, 6.0);
        let ear_left = ellipse(px, py, 12.0, 6.0, 2.4, 6.0);
        let ear_right = ellipse(px, py, 20.0, 6.0, 2.4, 6.0);
        let alpha = body.max(head).max(ear_left).max(ear_right);
        if alpha <= 0.0 {
            Color::TRANSPARENT
        } else {
            Color::WHITE.with_alpha(alpha)
        }
    })
}

fn main() {
    let mut seed = 0x9e37_79b9u32;
    let palette = [
        Color::SKYBLUE,
        Color::PINK,
        Color::LIME,
        Color::GOLD,
        Color::ORANGE,
        Color::VIOLET,
        Color::CYAN,
    ];

    let sprites: Vec<Sprite> = (0..COUNT)
        .map(|i| Sprite {
            pos: Vec2::new(lcg(&mut seed) * 1000.0, lcg(&mut seed) * 700.0),
            vel: Vec2::new(lcg(&mut seed) * 140.0 - 70.0, lcg(&mut seed) * 140.0 - 70.0),
            scale: 0.55 + lcg(&mut seed) * 1.2,
            tint: palette[i % palette.len()].with_alpha(0.9),
        })
        .collect();

    let config = Config::default()
        .with_title("cici :: 15000 bunnies")
        .with_size(1000, 700)
        .with_max_instances(COUNT + 4096);

    cici::run_state(
        config,
        (sprites, None::<Texture2D>),
        |(sprites, texture), g| {
            let w = g.screen_width();
            let h = g.screen_height();
            let dt = g.dt().min(0.05);

            g.clear(Color::from_hex(0x080c14));

            if texture.is_none() {
                *texture = Some(make_sprite(g));
            }
            let tex = texture.as_ref().unwrap();

            for sprite in sprites.iter_mut() {
                sprite.pos += sprite.vel * dt;

                if sprite.pos.x < -48.0 {
                    sprite.pos.x = w + 48.0;
                } else if sprite.pos.x > w + 48.0 {
                    sprite.pos.x = -48.0;
                }
                if sprite.pos.y < -48.0 {
                    sprite.pos.y = h + 48.0;
                } else if sprite.pos.y > h + 48.0 {
                    sprite.pos.y = -48.0;
                }

                let size = 32.0 * sprite.scale;
                g.draw_texture_ex(
                    &tex,
                    sprite.pos.x,
                    sprite.pos.y,
                    size,
                    size,
                    0.0,
                    sprite.tint,
                );
            }

            let fps = g.fps();
            let header = format!("{COUNT} bunnies - one batched instanced draw call");
            let stats = format!("{fps:.0} fps");
            g.draw_rectangle(0.0, 0.0, 620.0, 100.0, Color::BLACK.with_alpha(0.55));
            g.draw_text(&header, 24.0, 20.0, 30.0, Color::WHITE);
            g.draw_text(&stats, 24.0, 60.0, 22.0, Color::from_hex(0x9fe870));
        },
    );
}
