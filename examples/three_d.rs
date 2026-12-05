use cici::*;

fn main() {
    let mut angle = 0.0f32;

    cici::run(move || {
        angle += dt() * 0.5;
        clear_background(hex(0x0b1020));

        set_camera_3d(
            Camera3D::new(
                Vec3::new(angle.sin() * 4.0, 1.5, angle.cos() * 4.0),
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::Y,
            )
            .with_fov(std::f32::consts::FRAC_PI_3),
        );

        draw_plane(Vec3::new(0.0, -1.0, 0.0), Vec2::new(6.0, 6.0), GRAY);
        draw_cube(Vec3::new(-1.2, 0.0, 0.0), Vec3::splat(1.0), ORANGE);
        draw_sphere(Vec3::new(1.2, 0.0, 0.0), 0.7, SKYBLUE);
        draw_cube_wires(Vec3::ZERO, Vec3::splat(2.5), WHITE);
        draw_line_3d(Vec3::ZERO, Vec3::new(2.0, 1.0, 0.0), LIME);

        set_default_camera();
        draw_text("cici 3D", 24.0, 24.0, 32.0, WHITE);
        draw_text("Esc to quit", 24.0, 64.0, 18.0, GRAY);
        if is_key_pressed(Key::Escape) {
            request_quit();
        }
    });
}
