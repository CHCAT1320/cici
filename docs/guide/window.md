# 窗口与系统

## 窗口控制

```rust
set_title("my game");
set_window_size(1280.0, 720.0);
set_window_position(100, 100);
set_min_inner_size(640.0, 360.0);
set_max_inner_size(3840.0, 2160.0);
set_resizable(true);
set_decorations(true);
set_always_on_top(true);
set_cursor_visible(false);
set_cursor_grab(true);
set_cursor_icon(cici::winit::window::CursorIcon::Crosshair);
set_pixel_perfect(true);

let icon = Image::from_file("assets/icon.png")?;
set_window_icon(&icon)?;
request_quit();
```

## 显示器

```rust
if let Some(monitor) = current_monitor() {
    let size = monitor.size();
    let scale = monitor.scale_factor();
}
for monitor in available_monitors() {
    println!("{}x{}", monitor.size().width, monitor.size().height);
}
```

## 文件拖放

```rust
for path in dropped_files() {
    println!("dropped {}", path.display());
}
if let Some(path) = hovered_file() {
    println!("hovering {}", path.display());
}
```

## 剪贴板

```rust
cici::clipboard::set("hello")?;
let text = cici::clipboard::get()?;
```

## 退出

```rust
request_quit();
if quit_requested() {
    // 正在退出
}
```

`window()` 可取得原始 winit 窗口，用于访问未封装的窗口能力。
