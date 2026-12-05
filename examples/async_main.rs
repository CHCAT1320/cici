use cici::*;

#[cici::main("cici async")]
async fn main() {
    let mut t = 0.0f32;
    loop {
        t += dt();
        clear_background(hex(0x0b1020));
        draw_circle(
            screen_width() * 0.5 + (t * 2.0).cos() * 160.0,
            screen_height() * 0.5 + (t * 2.0).sin() * 100.0,
            36.0,
            ORANGE,
        );
        draw_text("async main", 24.0, 24.0, 32.0, WHITE);
        next_frame().await;
    }
}
