use std::collections::HashSet;

use crate::math::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    Num0,
    Num1,
    Num2,
    Num3,
    Num4,
    Num5,
    Num6,
    Num7,
    Num8,
    Num9,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    Space,
    Enter,
    Escape,
    Tab,
    Backspace,
    Delete,
    Insert,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    ShiftLeft,
    ShiftRight,
    ControlLeft,
    ControlRight,
    AltLeft,
    AltRight,
    SuperLeft,
    SuperRight,
    Minus,
    Equal,
    LeftBracket,
    RightBracket,
    Semicolon,
    Quote,
    Backquote,
    Comma,
    Period,
    Slash,
    Backslash,
    CapsLock,
    Pause,
    PrintScreen,
    ScrollLock,
    NumLock,
}

impl Key {
    pub(crate) fn from_winit(code: winit::keyboard::KeyCode) -> Option<Key> {
        use winit::keyboard::KeyCode as K;
        Some(match code {
            K::KeyA => Key::A,
            K::KeyB => Key::B,
            K::KeyC => Key::C,
            K::KeyD => Key::D,
            K::KeyE => Key::E,
            K::KeyF => Key::F,
            K::KeyG => Key::G,
            K::KeyH => Key::H,
            K::KeyI => Key::I,
            K::KeyJ => Key::J,
            K::KeyK => Key::K,
            K::KeyL => Key::L,
            K::KeyM => Key::M,
            K::KeyN => Key::N,
            K::KeyO => Key::O,
            K::KeyP => Key::P,
            K::KeyQ => Key::Q,
            K::KeyR => Key::R,
            K::KeyS => Key::S,
            K::KeyT => Key::T,
            K::KeyU => Key::U,
            K::KeyV => Key::V,
            K::KeyW => Key::W,
            K::KeyX => Key::X,
            K::KeyY => Key::Y,
            K::KeyZ => Key::Z,
            K::Digit0 => Key::Num0,
            K::Digit1 => Key::Num1,
            K::Digit2 => Key::Num2,
            K::Digit3 => Key::Num3,
            K::Digit4 => Key::Num4,
            K::Digit5 => Key::Num5,
            K::Digit6 => Key::Num6,
            K::Digit7 => Key::Num7,
            K::Digit8 => Key::Num8,
            K::Digit9 => Key::Num9,
            K::F1 => Key::F1,
            K::F2 => Key::F2,
            K::F3 => Key::F3,
            K::F4 => Key::F4,
            K::F5 => Key::F5,
            K::F6 => Key::F6,
            K::F7 => Key::F7,
            K::F8 => Key::F8,
            K::F9 => Key::F9,
            K::F10 => Key::F10,
            K::F11 => Key::F11,
            K::F12 => Key::F12,
            K::Space => Key::Space,
            K::Enter => Key::Enter,
            K::Escape => Key::Escape,
            K::Tab => Key::Tab,
            K::Backspace => Key::Backspace,
            K::Delete => Key::Delete,
            K::Insert => Key::Insert,
            K::ArrowLeft => Key::Left,
            K::ArrowRight => Key::Right,
            K::ArrowUp => Key::Up,
            K::ArrowDown => Key::Down,
            K::Home => Key::Home,
            K::End => Key::End,
            K::PageUp => Key::PageUp,
            K::PageDown => Key::PageDown,
            K::ShiftLeft => Key::ShiftLeft,
            K::ShiftRight => Key::ShiftRight,
            K::ControlLeft => Key::ControlLeft,
            K::ControlRight => Key::ControlRight,
            K::AltLeft => Key::AltLeft,
            K::AltRight => Key::AltRight,
            K::SuperLeft => Key::SuperLeft,
            K::SuperRight => Key::SuperRight,
            K::Minus => Key::Minus,
            K::Equal => Key::Equal,
            K::BracketLeft => Key::LeftBracket,
            K::BracketRight => Key::RightBracket,
            K::Semicolon => Key::Semicolon,
            K::Quote => Key::Quote,
            K::Backquote => Key::Backquote,
            K::Comma => Key::Comma,
            K::Period => Key::Period,
            K::Slash => Key::Slash,
            K::Backslash => Key::Backslash,
            K::CapsLock => Key::CapsLock,
            K::Pause => Key::Pause,
            K::PrintScreen => Key::PrintScreen,
            K::ScrollLock => Key::ScrollLock,
            K::NumLock => Key::NumLock,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

impl MouseButton {
    pub(crate) fn from_winit(button: winit::event::MouseButton) -> Option<MouseButton> {
        use winit::event::MouseButton as M;
        Some(match button {
            M::Left => MouseButton::Left,
            M::Right => MouseButton::Right,
            M::Middle => MouseButton::Middle,
            M::Back => MouseButton::Back,
            M::Forward => MouseButton::Forward,
            M::Other(_) => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchPhase {
    Started,
    Moved,
    Ended,
    Cancelled,
}

#[derive(Clone, Copy, Debug)]
pub struct Touch {
    pub id: u64,
    pub phase: TouchPhase,
    pub position: Vec2,
}

#[derive(Debug, Default)]
pub struct InputState {
    keys_down: HashSet<Key>,
    keys_pressed: HashSet<Key>,
    keys_released: HashSet<Key>,
    mouse_down: HashSet<MouseButton>,
    mouse_pressed: HashSet<MouseButton>,
    mouse_released: HashSet<MouseButton>,
    mouse_pos: Vec2,
    wheel: Vec2,
    typed: String,
    shift: bool,
    ctrl: bool,
    alt: bool,
    super_key: bool,
    touches: Vec<Touch>,
    last_pressed: Option<Key>,
    dropped_files: Vec<std::path::PathBuf>,
    hovered_file: Option<std::path::PathBuf>,
}

impl InputState {
    pub(crate) fn on_key(&mut self, key: Key, down: bool, repeat: bool) {
        if down {
            match key {
                Key::ShiftLeft | Key::ShiftRight => self.shift = true,
                Key::ControlLeft | Key::ControlRight => self.ctrl = true,
                Key::AltLeft | Key::AltRight => self.alt = true,
                Key::SuperLeft | Key::SuperRight => self.super_key = true,
                _ => {}
            }
            if self.keys_down.insert(key) && !repeat {
                self.keys_pressed.insert(key);
                self.last_pressed = Some(key);
            }
        } else {
            match key {
                Key::ShiftLeft | Key::ShiftRight => self.shift = false,
                Key::ControlLeft | Key::ControlRight => self.ctrl = false,
                Key::AltLeft | Key::AltRight => self.alt = false,
                Key::SuperLeft | Key::SuperRight => self.super_key = false,
                _ => {}
            }
            self.keys_down.remove(&key);
            self.keys_pressed.remove(&key);
            self.keys_released.insert(key);
        }
    }

    pub(crate) fn on_mouse_button(&mut self, button: MouseButton, down: bool) {
        if down {
            if self.mouse_down.insert(button) {
                self.mouse_pressed.insert(button);
            }
        } else {
            self.mouse_down.remove(&button);
            self.mouse_pressed.remove(&button);
            self.mouse_released.insert(button);
        }
    }

    pub(crate) fn set_mouse_pos(&mut self, pos: Vec2) {
        self.mouse_pos = pos;
    }

    pub(crate) fn add_wheel(&mut self, delta: Vec2) {
        self.wheel += delta;
    }

    pub(crate) fn add_char(&mut self, c: char) {
        self.typed.push(c);
    }

    pub(crate) fn on_touch(&mut self, id: u64, phase: TouchPhase, position: Vec2) {
        self.touches.push(Touch {
            id,
            phase,
            position,
        });
    }

    pub(crate) fn push_dropped_file(&mut self, path: std::path::PathBuf) {
        self.dropped_files.push(path);
    }

    pub(crate) fn set_hovered_file(&mut self, path: Option<std::path::PathBuf>) {
        self.hovered_file = path;
    }

    pub(crate) fn clear(&mut self) {
        self.keys_down.clear();
        self.keys_pressed.clear();
        self.keys_released.clear();
        self.mouse_down.clear();
        self.mouse_pressed.clear();
        self.mouse_released.clear();
        self.shift = false;
        self.ctrl = false;
        self.alt = false;
        self.super_key = false;
        self.last_pressed = None;
    }

    pub(crate) fn end_frame(&mut self) {
        self.keys_pressed.clear();
        self.keys_released.clear();
        self.mouse_pressed.clear();
        self.mouse_released.clear();
        self.wheel = Vec2::ZERO;
        self.typed.clear();
        self.touches.clear();
        self.dropped_files.clear();
    }

    #[inline]
    pub fn is_key_down(&self, key: Key) -> bool {
        self.keys_down.contains(&key)
    }

    #[inline]
    pub fn is_key_pressed(&self, key: Key) -> bool {
        self.keys_pressed.contains(&key)
    }

    #[inline]
    pub fn is_key_released(&self, key: Key) -> bool {
        self.keys_released.contains(&key)
    }

    #[inline]
    pub fn is_mouse_button_down(&self, button: MouseButton) -> bool {
        self.mouse_down.contains(&button)
    }

    #[inline]
    pub fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
        self.mouse_pressed.contains(&button)
    }

    #[inline]
    pub fn is_mouse_button_released(&self, button: MouseButton) -> bool {
        self.mouse_released.contains(&button)
    }

    #[inline]
    pub fn mouse_position(&self) -> Vec2 {
        self.mouse_pos
    }

    #[inline]
    pub fn mouse_x(&self) -> f32 {
        self.mouse_pos.x
    }

    #[inline]
    pub fn mouse_y(&self) -> f32 {
        self.mouse_pos.y
    }

    #[inline]
    pub fn mouse_wheel(&self) -> Vec2 {
        self.wheel
    }

    #[inline]
    pub fn typed_text(&self) -> &str {
        &self.typed
    }

    #[inline]
    pub fn shift_down(&self) -> bool {
        self.shift
    }

    #[inline]
    pub fn ctrl_down(&self) -> bool {
        self.ctrl
    }

    #[inline]
    pub fn alt_down(&self) -> bool {
        self.alt
    }

    #[inline]
    pub fn super_down(&self) -> bool {
        self.super_key
    }

    pub fn keys_down(&self) -> impl Iterator<Item = Key> + '_ {
        self.keys_down.iter().copied()
    }

    pub fn keys_pressed(&self) -> impl Iterator<Item = Key> + '_ {
        self.keys_pressed.iter().copied()
    }

    pub fn last_key_pressed(&self) -> Option<Key> {
        self.last_pressed
    }

    pub fn touches(&self) -> &[Touch] {
        &self.touches
    }

    pub fn touch_position(&self, id: u64) -> Option<Vec2> {
        self.touches
            .iter()
            .rev()
            .find(|touch| touch.id == id)
            .map(|touch| touch.position)
    }

    pub fn dropped_files(&self) -> &[std::path::PathBuf] {
        &self.dropped_files
    }

    pub fn hovered_file(&self) -> Option<&std::path::Path> {
        self.hovered_file.as_deref()
    }
}
