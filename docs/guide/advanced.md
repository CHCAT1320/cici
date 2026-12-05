# 系统与进阶

## async main

```rust
use cici::*;

#[cici::main("my game")]
async fn main() {
    loop {
        clear_background(hex(0x0b1020));
        draw_circle(mouse_x(), mouse_y(), 32.0, ORANGE);
        next_frame().await;
    }
}
```

宏把 async 主体作为协程启动；`next_frame()` 等待下一帧，配合 `coroutine::start` 也可以启动额外协程。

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

显示器与文件拖放：

```rust
if let Some(monitor) = current_monitor() {
    let size = monitor.size();
}
for path in dropped_files() {
    println!("dropped {}", path.display());
}
if let Some(path) = hovered_file() {
    println!("hovering {}", path.display());
}
```

剪贴板：

```rust
cici::clipboard::set("hello")?;
let text = cici::clipboard::get()?;
```

## 输入与诊断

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

资源路径默认相对当前工作目录；统一设置资源目录：

```rust
set_pc_assets_folder("assets");
let tex  = load_texture("player.png")?;
let font = load_font("font.ttf")?;
let data = load_file("level.json")?;
let text = load_string("readme.txt")?;
```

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

## 裁剪与视口

```rust
set_scissor(40.0, 40.0, 240.0, 120.0);
draw_rectangle(0.0, 0.0, 800.0, 600.0, RED); // 只显示裁剪区
clear_scissor();

set_viewport(40.0, 400.0, 320.0, 180.0);
draw_scene();                                 // 整个画面缩放到视口内
clear_viewport();
```

裁剪按实例生效，可以和批处理、相机同时使用；视口会改变投影矩阵。

## 协程

```rust
coroutine::start(async {
    for i in 0..10 {
        println!("frame {i}");
        coroutine::next_frame().await;
    }
});

println!("active coroutines: {}", coroutine::active_count());
```

协程每帧推进一次，可以调用全局绘制/输入函数。

## 日期

```rust
let seconds = date::now();     // Unix 时间，秒
let utc = date::now_utc();
```

## 异步加载

`load_texture_async`、`load_font_async`、`load_sound_async`、`load_music_async` 在桌面端读取文件，在 Web 端使用 `fetch`。

```rust
let texture = load_texture_async("assets/player.png").await?;
```

配合任意异步执行器使用；在 Web 上需要在用户手势后开始音频。

## 自定义 wgpu 渲染

`on_render_pass` 在主渲染之后插入一次原始 wgpu pass，使用当前窗口或 RenderTarget 的视图：

```rust
on_render_pass(|device, queue, view, encoder| {
    // 创建/复用自己的 pipeline，并在这里 begin_render_pass
});
```

它适合自定义 Shader、后处理或接入已有 wgpu 渲染代码。

## 网络

桌面端提供最小 UDP 封装：

```rust
let socket = network::UdpSocket::bind("0.0.0.0:4000")?;
socket.set_nonblocking(true)?;
let mut buf = [0u8; 1024];
if let Ok((len, addr)) = socket.recv_from(&mut buf) {
    socket.send_to(&buf[..len], addr)?;
}
```

WASM 目标不提供网络模块，请使用浏览器 WebSocket/WebRTC。

WebSocket 客户端（桌面）：

```rust
let mut ws = network::WebSocket::connect("ws://127.0.0.1:8080")?;
ws.send_text("hello")?;
if let Some(message) = ws.read()? {
    match message {
        network::WebSocketMessage::Text(text) => println!("{text}"),
        network::WebSocketMessage::Binary(data) => println!("{} bytes", data.len()),
        _ => {}
    }
}
```

## 音频总音量

```rust
set_master_volume(0.8);
let volume = master_volume();
let mut music = load_music_with("assets/bgm.ogg", MusicParams {
    playback_rate: 1.25, // 载入时变调/变速
    ..Default::default()
})?;
```

`Music::set_volume` 与音效 `play_volume` 会乘以总音量。载入时的 `playback_rate` 用于变调/变速。

## Camera2D 离屏渲染

```rust
let rt = render_target(512, 512);
set_camera(Camera2D::at(0.0, 0.0).with_render_target(rt.clone()));
draw_scene();
set_camera(Camera2D::default());

draw_texture(rt.texture(), 40.0, 40.0, WHITE);
```

切换相机会把已绘制内容写入旧目标，因此同一帧内可以先画离屏、再切回屏幕。
