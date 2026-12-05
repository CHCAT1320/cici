# 系统与进阶

## 窗口控制

```rust
set_title("my game");
set_window_size(1280.0, 720.0);
set_window_position(100, 100);
set_cursor_visible(false);
set_cursor_grab(true);       // 锁定鼠标

let icon = Image::from_file("assets/icon.png")?;
set_window_icon(&icon)?;

request_quit();              // 结束事件循环
```

`window()` 返回 `Arc<winit::window::Window>`，可以直接调用 winit 的其余窗口方法。`quit_requested()` 可查询退出状态。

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

协程在每帧开始时被轮询一次，可以调用全局绘制/输入函数。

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
