use winit::event::{ElementState, MouseScrollDelta, WindowEvent};

use crate::graphics::Graphics;
use crate::input::{Key, MouseButton};
use crate::math::Vec2;

pub(crate) fn handle_input(gfx: &mut Graphics, event: &WindowEvent) {
    match event {
        WindowEvent::KeyboardInput { event, .. } => {
            if let winit::keyboard::PhysicalKey::Code(code) = event.physical_key {
                if let Some(key) = Key::from_winit(code) {
                    gfx.input_mut()
                        .on_key(key, event.state == ElementState::Pressed, event.repeat);
                }
            }
            if event.state == ElementState::Pressed {
                if let Some(text) = event.text.as_ref() {
                    for c in text.chars() {
                        if !c.is_control() {
                            gfx.input_mut().add_char(c);
                        }
                    }
                }
            }
        }
        WindowEvent::CursorMoved { position, .. } => {
            let dpi = gfx.dpi_scale();
            gfx.input_mut()
                .set_mouse_pos(Vec2::new(position.x as f32 / dpi, position.y as f32 / dpi));
        }
        WindowEvent::MouseInput { state, button, .. } => {
            if let Some(button) = MouseButton::from_winit(*button) {
                gfx.input_mut()
                    .on_mouse_button(button, *state == ElementState::Pressed);
            }
        }
        WindowEvent::MouseWheel { delta, .. } => {
            let dpi = gfx.dpi_scale();
            let delta = match delta {
                MouseScrollDelta::LineDelta(x, y) => Vec2::new(*x, *y),
                MouseScrollDelta::PixelDelta(pos) => {
                    Vec2::new(pos.x as f32 / dpi, pos.y as f32 / dpi)
                }
            };
            gfx.input_mut().add_wheel(delta);
        }
        WindowEvent::Touch(touch) => {
            let dpi = gfx.dpi_scale();
            let phase = match touch.phase {
                winit::event::TouchPhase::Started => crate::input::TouchPhase::Started,
                winit::event::TouchPhase::Moved => crate::input::TouchPhase::Moved,
                winit::event::TouchPhase::Ended => crate::input::TouchPhase::Ended,
                winit::event::TouchPhase::Cancelled => crate::input::TouchPhase::Cancelled,
            };
            gfx.input_mut().on_touch(
                touch.id,
                phase,
                Vec2::new(
                    touch.location.x as f32 / dpi,
                    touch.location.y as f32 / dpi,
                ),
            );
        }
        WindowEvent::Focused(false) => {
            gfx.input_mut().clear();
        }
        WindowEvent::DroppedFile(path) => {
            gfx.input_mut().push_dropped_file(path.clone());
        }
        WindowEvent::HoveredFile(path) => {
            gfx.input_mut().set_hovered_file(Some(path.clone()));
        }
        WindowEvent::HoveredFileCancelled => {
            gfx.input_mut().set_hovered_file(None);
        }
        _ => {}
    }
}
