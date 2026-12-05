use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use crate::color::Color;
use crate::math::Vec2;
use crate::{
    clear_scissor, draw_rectangle, draw_rounded_rectangle, draw_rounded_rectangle_lines,
    draw_text, draw_triangle, elapsed, is_key_pressed, is_mouse_button_down,
    is_mouse_button_pressed, measure_text, mouse_position, mouse_wheel, set_scissor, typed_text,
    Key, MouseButton,
};

#[derive(Default)]
struct UiState {
    focus: Option<u64>,
    windows: HashMap<u64, (f32, f32)>,
    drag: Option<(u64, Vec2)>,
    scroll: HashMap<u64, f32>,
}

thread_local! {
    static UI: RefCell<UiState> = RefCell::new(UiState::default());
}

const PANEL: Color = Color::new(0.102, 0.102, 0.149, 0.961);
const PANEL_BORDER: Color = Color::new(0.275, 0.275, 0.376, 1.0);
const BUTTON: Color = Color::new(0.188, 0.196, 0.275, 1.0);
const BUTTON_HOT: Color = Color::new(0.282, 0.298, 0.408, 1.0);
const ACCENT: Color = Color::GOLD;
const TEXT: Color = Color::new(0.910, 0.910, 0.941, 1.0);
const MUTED: Color = Color::new(0.627, 0.627, 0.690, 1.0);

fn hash_id(label: &str, seed: u64) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    label.hash(&mut hasher);
    seed.hash(&mut hasher);
    hasher.finish()
}

fn hovered(x: f32, y: f32, w: f32, h: f32) -> bool {
    let m = mouse_position();
    m.x >= x && m.x <= x + w && m.y >= y && m.y <= y + h
}

fn clicked(x: f32, y: f32, w: f32, h: f32) -> bool {
    is_mouse_button_pressed(MouseButton::Left) && hovered(x, y, w, h)
}

pub fn label(text: &str, x: f32, y: f32, size: f32) {
    draw_text(text, x, y, size, TEXT);
}

pub fn panel(x: f32, y: f32, w: f32, h: f32) {
    draw_rounded_rectangle(x + 3.0, y + 4.0, w, h, 8.0, Color::from_rgba8(0, 0, 0, 70));
    draw_rounded_rectangle(x, y, w, h, 8.0, PANEL);
    draw_rounded_rectangle_lines(x, y, w, h, 8.0, 1.0, PANEL_BORDER);
}

pub fn window(title: &str, x: f32, y: f32, w: f32, h: f32, body: impl FnOnce()) {
    panel(x, y, w, h);
    draw_rectangle(x + 1.0, y + 1.0, w - 2.0, 30.0, Color::from_rgba8(20, 20, 30, 255));
    draw_text(title, x + 12.0, y + 9.0, 18.0, TEXT);
    body();
}

/// Like [`window`], but the title bar can be dragged. `body` receives the
/// current window origin so contents can be laid out relative to it.
pub fn window_draggable(
    title: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    body: impl FnOnce(f32, f32),
) {
    let id = hash_id(title, 0);
    let mut origin = UI.with(|ui| {
        let mut ui = ui.borrow_mut();
        let mut origin = *ui.windows.entry(id).or_insert((x, y));
        let mouse = mouse_position();
        if is_mouse_button_pressed(MouseButton::Left)
            && mouse.x >= origin.0
            && mouse.x <= origin.0 + w
            && mouse.y >= origin.1
            && mouse.y <= origin.1 + 30.0
        {
            ui.drag = Some((id, mouse - Vec2::new(origin.0, origin.1)));
        }
        if !is_mouse_button_down(MouseButton::Left) {
            ui.drag = None;
        }
        if let Some((drag_id, offset)) = ui.drag {
            if drag_id == id {
                origin = (mouse.x - offset.x, mouse.y - offset.y);
                ui.windows.insert(id, origin);
            }
        }
        origin
    });
    if origin.1 < 0.0 {
        origin.1 = 0.0;
    }
    panel(origin.0, origin.1, w, h);
    draw_rectangle(
        origin.0 + 1.0,
        origin.1 + 1.0,
        w - 2.0,
        30.0,
        Color::from_rgba8(20, 20, 30, 255),
    );
    draw_text(title, origin.0 + 12.0, origin.1 + 9.0, 18.0, TEXT);
    body(origin.0, origin.1);
}

pub fn popup(x: f32, y: f32, w: f32, h: f32, body: impl FnOnce()) {
    panel(x, y, w, h);
    body();
}

pub fn tree_node(label_text: &str, x: f32, y: f32, expanded: &mut bool) -> bool {
    let changed = clicked(x, y, 240.0, 22.0);
    if changed {
        *expanded = !*expanded;
    }
    let tri = if *expanded {
        [Vec2::new(x, y + 5.0), Vec2::new(x + 10.0, y + 5.0), Vec2::new(x + 5.0, y + 12.0)]
    } else {
        [Vec2::new(x + 4.0, y + 3.0), Vec2::new(x + 4.0, y + 15.0), Vec2::new(x + 12.0, y + 9.0)]
    };
    draw_triangle(tri[0], tri[1], tri[2], MUTED);
    draw_text(label_text, x + 18.0, y + 1.0, 18.0, TEXT);
    changed
}

/// Clips and scrolls a region. `body` receives the current scroll offset.
pub fn scroll_area(
    id: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    content_height: f32,
    body: impl FnOnce(f32),
) {
    let key = hash_id(id, x as u64);
    let max = (content_height - h).max(0.0);
    let scroll = UI.with(|ui| {
        let mut ui = ui.borrow_mut();
        let value = ui.scroll.entry(key).or_insert(0.0);
        if hovered(x, y, w, h) {
            *value -= mouse_wheel().y * 24.0;
        }
        *value = value.clamp(0.0, max);
        *value
    });

    set_scissor(x, y, w, h);
    body(scroll);
    clear_scissor();

    if max > 0.0 {
        draw_rounded_rectangle(x + w - 6.0, y, 4.0, h, 2.0, BUTTON);
        let bar = (h / content_height) * h;
        let bar_y = y + (scroll / max) * (h - bar);
        draw_rounded_rectangle(x + w - 6.0, bar_y, 4.0, bar, 2.0, ACCENT);
    }
}

/// Simple vertical layout cursor.
pub struct Layout {
    pub x: f32,
    pub y: f32,
    pub spacing: f32,
}

impl Layout {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            spacing: 8.0,
        }
    }

    pub fn next(&mut self, height: f32) -> (f32, f32) {
        let at = (self.x, self.y);
        self.y += height + self.spacing;
        at
    }
}

pub fn button(label_text: &str, x: f32, y: f32, w: f32, h: f32) -> bool {
    let hot = hovered(x, y, w, h);
    draw_rounded_rectangle(x, y, w, h, 6.0, if hot { BUTTON_HOT } else { BUTTON });
    draw_rounded_rectangle_lines(x, y, w, h, 6.0, 1.0, PANEL_BORDER);
    let measured = measure_text(label_text, 18.0);
    draw_text(
        label_text,
        x + (w - measured.width) * 0.5,
        y + (h - measured.height) * 0.5,
        18.0,
        if hot { ACCENT } else { TEXT },
    );
    clicked(x, y, w, h)
}

pub fn checkbox(label_text: &str, x: f32, y: f32, value: &mut bool) -> bool {
    let size = 20.0;
    if clicked(x, y, size + 8.0 + 200.0, size) {
        *value = !*value;
        return true;
    }
    draw_rounded_rectangle(x, y, size, size, 4.0, BUTTON);
    if *value {
        draw_rounded_rectangle(x + 4.0, y + 4.0, size - 8.0, size - 8.0, 2.0, ACCENT);
    }
    draw_text(label_text, x + size + 10.0, y + 1.0, 18.0, TEXT);
    false
}

pub fn slider(label_text: &str, x: f32, y: f32, w: f32, value: &mut f32, min: f32, max: f32) {
    let m = mouse_position();
    let track_y = y + 26.0;
    let inside = m.x >= x && m.x <= x + w && m.y >= track_y - 8.0 && m.y <= track_y + 8.0;
    if is_mouse_button_down(MouseButton::Left) && inside {
        let t = ((m.x - x) / w).clamp(0.0, 1.0);
        *value = min + (max - min) * t;
    }
    let t = ((*value - min) / (max - min).max(0.0001)).clamp(0.0, 1.0);
    draw_text(label_text, x, y, 17.0, TEXT);
    draw_rounded_rectangle(x, track_y - 2.0, w, 4.0, 2.0, BUTTON);
    draw_rounded_rectangle(x, track_y - 2.0, w * t, 4.0, 2.0, ACCENT);
    draw_rounded_rectangle(x + w * t - 7.0, track_y - 7.0, 14.0, 14.0, 7.0, ACCENT);
    let value_text = format!("{value:.2}");
    let measured = measure_text(&value_text, 15.0);
    draw_text(&value_text, x + w - measured.width, y, 15.0, MUTED);
}

pub fn text_input(label_text: &str, x: f32, y: f32, w: f32, text: &mut String) -> bool {
    let id = hash_id(label_text, x as u64);
    if clicked(x, y, w, 32.0) {
        UI.with(|ui| ui.borrow_mut().focus = Some(id));
    }
    let focused = UI.with(|ui| ui.borrow().focus == Some(id));
    if focused {
        for c in typed_text().chars() {
            if !c.is_control() {
                text.push(c);
            }
        }
        if is_key_pressed(Key::Backspace) {
            text.pop();
        }
    }

    draw_rounded_rectangle(x, y, w, 32.0, 5.0, BUTTON);
    draw_rounded_rectangle_lines(
        x,
        y,
        w,
        32.0,
        5.0,
        if focused { 2.0 } else { 1.0 },
        if focused { ACCENT } else { PANEL_BORDER },
    );
    let display = if text.is_empty() { label_text.to_string() } else { text.clone() };
    draw_text(
        &display,
        x + 10.0,
        y + 7.0,
        18.0,
        if text.is_empty() { MUTED } else { TEXT },
    );
    if focused && (elapsed() * 2.0) as u32 % 2 == 0 {
        let measured = measure_text(text, 18.0);
        draw_rectangle(x + 10.0 + measured.width, y + 6.0, 2.0, 20.0, ACCENT);
    }
    focused
}

pub fn mouse_in(x: f32, y: f32, w: f32, h: f32) -> bool {
    hovered(x, y, w, h)
}

pub fn mouse_pos() -> Vec2 {
    mouse_position()
}
