use cici::*;

fn main() {
    let mut frame = 0u32;
    let mut checkbox = false;
    let mut slider = 0.5f32;
    let mut text = String::new();
    let mut target: Option<RenderTarget> = None;
    let mut wrote_target = false;

    cici::run(move || {
        frame += 1;
        if target.is_none() {
            target = Some(render_target(256, 256));
        }
        let rt = target.as_ref().unwrap();

        if frame % 2 == 0 {
            set_render_target(rt);
            clear_background(hex(0x202030));
            draw_circle(128.0, 128.0, 60.0, ORANGE);
            draw_text("RT", 90.0, 100.0, 48.0, WHITE);
            clear_render_target();
            wrote_target = true;
            return;
        }

        clear_background(hex(0x0b1020));

        let mut image = Image::new(16, 16, SKYBLUE);
        image.set_pixel(0, 0, RED);
        image.set_pixel(15, 15, GREEN);
        let tex = texture_from_image(&image);
        tex.set_filter(FilterMode::Nearest);
        tex.set_wrap(WrapMode::Repeat);

        draw_texture_params(
            &tex,
            16.0,
            16.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(64.0, 64.0)),
                flip_x: true,
                pivot: Some(Vec2::new(32.0, 32.0)),
                rotation: 0.2,
                ..Default::default()
            },
        );
        if wrote_target {
            draw_texture(rt.texture(), 300.0, 16.0, WHITE);
        }

        draw_text_ex(
            "rotated text",
            120.0,
            120.0,
            TextParams {
                font_size: 28.0,
                font_scale_aspect: 0.8,
                rotation: -0.25,
                letter_spacing: 2.0,
                ..Default::default()
            },
        );

        draw_ellipse(80.0, 220.0, 50.0, 24.0, LIME);
        draw_ellipse_lines(180.0, 220.0, 50.0, 24.0, 3.0, GOLD);
        draw_arc(Vec2::new(280.0, 220.0), 40.0, 0.0, 4.0, 24, 4.0, PINK);
        draw_ring(Vec2::new(360.0, 220.0), 30.0, 6.0, CYAN);
        draw_triangle_lines(
            Vec2::new(80.0, 280.0),
            Vec2::new(140.0, 280.0),
            Vec2::new(110.0, 330.0),
            2.0,
            WHITE,
        );
        draw_polygon_lines(
            &[
                Vec2::new(200.0, 280.0),
                Vec2::new(260.0, 280.0),
                Vec2::new(230.0, 330.0),
            ],
            2.0,
            WHITE,
        );

        set_scissor(20.0, 350.0, 180.0, 60.0);
        draw_rectangle(0.0, 340.0, 400.0, 80.0, RED);
        clear_scissor();

        set_viewport(220.0, 350.0, 160.0, 60.0);
        draw_rectangle(220.0, 350.0, 160.0, 60.0, BLUE);
        clear_viewport();

        ui::window("cici ui", 360.0, 300.0, 220.0, 190.0, || {
            ui::label("widgets", 372.0, 338.0, 18.0);
            if ui::button("Click", 372.0, 365.0, 100.0, 30.0) {
                println!("[ui] button");
            }
            ui::checkbox("toggle", 372.0, 405.0, &mut checkbox);
            ui::slider("value", 372.0, 440.0, 160.0, &mut slider, 0.0, 1.0);
        });
        ui::text_input("type here", 20.0, 430.0, 300.0, &mut text);
    });
}
