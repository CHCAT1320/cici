# 输入

所有输入都可以通过全局函数读取，坐标已经换算为逻辑像素。

## 键盘

```rust
if is_key_down(Key::W) { /* 按住 */ }
if is_key_pressed(Key::Space) { /* 本帧刚按下 */ }
if is_key_released(Key::Escape) { /* 本帧刚松开 */ }
```

- `pressed` / `released` 只在对应帧为 `true`，帧末自动清理。
- 按键使用物理键位（`PhysicalKey`），与键盘布局无关；WASD 建议使用 `Key::W/A/S/D`。
- 常用键：`A`–`Z`、`Num0`–`Num9`、`Space`、`Enter`、`Escape`、`Tab`、`Backspace`、`Delete`、方向键、`F1`–`F12`、`ShiftLeft/Right`、`ControlLeft/Right`、`AltLeft/Right` 等。

## 鼠标

```rust
let p = mouse_position();      // Vec2
let x = mouse_x();
let y = mouse_y();

if is_mouse_button_down(MouseButton::Left) { }
if is_mouse_button_pressed(MouseButton::Right) { }
if is_mouse_button_released(MouseButton::Middle) { }

let wheel = mouse_wheel();     // 本帧滚动量
```

`mouse_wheel()` 在本帧内累加，帧末清零。滚轮向上一般为正 y。

## 文本输入

```rust
for c in typed_text().chars() {
    input.push(c);
}
```

`typed_text()` 返回本帧产生的可打印字符。控制键（回车、退格等）需要自己处理：

```rust
if is_key_pressed(Key::Backspace) { input.pop(); }
if is_key_pressed(Key::Enter) { input.push('\n'); }
```

## 修饰键

```rust
shift_down();
ctrl_down();
alt_down();
```

## 完整示例

```rust
use cici::*;

struct Player {
    pos: Vec2,
    speed: f32,
}

fn main() {
    let player = Player { pos: Vec2::new(480.0, 320.0), speed: 340.0 };

    cici::run_state(player, |player| {
        let mut dir = Vec2::ZERO;
        if is_key_down(Key::A) || is_key_down(Key::Left) { dir.x -= 1.0; }
        if is_key_down(Key::D) || is_key_down(Key::Right) { dir.x += 1.0; }
        if is_key_down(Key::W) || is_key_down(Key::Up) { dir.y -= 1.0; }
        if is_key_down(Key::S) || is_key_down(Key::Down) { dir.y += 1.0; }

        if dir.length_squared() > 0.0 {
            player.pos += dir.normalize() * player.speed * dt();
        }

        if is_mouse_button_down(MouseButton::Left) {
            let m = mouse_position();
            draw_line(player.pos.x, player.pos.y, m.x, m.y, 2.0, SKYBLUE);
        }

        clear(hex(0x0a0f18));
        draw_circle(player.pos.x, player.pos.y, 20.0, ORANGE);
        draw_circle_lines(mouse_x(), mouse_y(), 12.0, 2.0, LIME);
    });
}
```

## 焦点与暂停

窗口失去焦点时会清空按键与鼠标状态，避免“卡键”。窗口最小化或被遮挡时渲染仍会继续，逻辑与计时不受影响。

## 触摸

```rust
for touch in touches() {
    // touch.id: u64, touch.phase: TouchPhase, touch.position: Vec2
}
if let Some(pos) = touch_position(0) {
    draw_circle(pos.x, pos.y, 24.0, ORANGE);
}
```

`touches()` 返回本帧的触摸事件列表，帧末清空；`touch_position(id)` 返回该指最近的位置。

## 按键列表与诊断

```rust
let held = keys_down();
let pressed = keys_pressed();
let last = last_key_pressed();
if super_down() { /* ... */ }

println!(
    "draw calls={} batches={} instances={} fps={}",
    draw_calls(), batch_count(), instance_count(), fps()
);
```

`with_input(|input| ...)` 可以访问完整 `InputState`。