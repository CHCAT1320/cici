<p align="center">
  <img src="docs/public/logo.svg" width="96" height="96" alt="cici logo">
</p>

<h1 align="center">cici</h1>

<p align="center">
  简单、强大、跨平台的 Rust 游戏库
  <br>
  <sub>A simple, powerful, cross-platform game library for Rust.</sub>
</p>

<p align="center">
  <a href="#平台支持">平台</a> ·
  <a href="#快速开始">快速开始</a> ·
  <a href="#示例">示例</a> ·
  <a href="#许可证">许可证</a>
</p>

---

cici 是一个面向 2D 游戏的 Rust 库。矩形、圆角矩形、圆、线、三角形、多边形、纹理和文字都走同一条基于 **wgpu** 的实例化批处理管线；音频由低延迟的 [sasa](https://github.com/Mivik/sasa) 提供。同一份代码可以运行在 **Vulkan / OpenGL / OpenGL ES / DirectX 12 / Metal / WebGPU** 上。

<p align="center">
  <img src="docs/public/screenshots/shapes.png" alt="cici shapes example" width="720">
</p>

## 特性

- **统一渲染管线**：2D 图元、纹理和文字自动合批，大量精灵通常只需要少量绘制调用。
- **简单 API**：一个 `cici::run` 闭包即可开始；需要状态时使用 `run_state`。
- **后端自动选择**：Windows 上可选 DX12 / Vulkan / OpenGL，macOS 使用 Metal，浏览器使用 WebGPU 并回退 WebGL。
- **抗锯齿可选**：SDF 抗锯齿（默认）或 SDF + 4x MSAA。
- **文字开箱可用**：桌面优先加载系统字体，找不到时回退到内置字体；支持多行、缩放、旋转、字间距和测量。
- **纹理与离屏渲染**：`Image` 像素读写、PNG 导出、`FilterMode` / `WrapMode`、`RenderTarget` 和截图。
- **内置音频**：WAV / MP3 / AAC / FLAC / OGG，支持音效、音乐、淡入淡出和低通滤波。
- **即时 UI 与 3D**：窗口、按钮、复选框、滑块、文本输入，以及 `Camera3D` 和基础 3D 图元。
- **异步与跨平台**：`#[cici::main]` + `next_frame().await`，支持 wasm32、Android 和 iOS 静态库接入。
- **wgpu 互操作**：公开 `wgpu` 类型，可通过 `on_render_pass` 插入自定义 wgpu 渲染。

> cici 仍处于快速迭代阶段，0.x 版本的 API 可能发生变化。

## 快速开始

要求 **Rust 1.80+**（2021 edition）。

```toml
[dependencies]
cici = "0.1"
```

最小示例：

```rust
use cici::*;

fn main() {
    cici::run(|| {
        clear_background(hex(0x101820));

        let t = elapsed();
        let x = screen_width() * 0.5 + t.cos() * 160.0;
        let y = screen_height() * 0.5 + t.sin() * 100.0;

        draw_circle(x, y, 48.0, ORANGE);
        draw_text("Hello, cici!", 24.0, 64.0, 48.0, WHITE);
    });
}
```

闭包每帧调用一次。绘制、输入、时间和音频都提供全局函数；闭包是 `FnMut`，可以直接捕获可变状态。状态较多时使用 `run_state`：

```rust
use cici::*;

struct Game {
    pos: Vec2,
    speed: f32,
}

fn main() {
    let game = Game {
        pos: Vec2::new(480.0, 320.0),
        speed: 320.0,
    };

    cici::run_state(game, |game| {
        let mut dir = Vec2::ZERO;
        if is_key_down(Key::A) { dir.x -= 1.0; }
        if is_key_down(Key::D) { dir.x += 1.0; }
        if is_key_down(Key::W) { dir.y -= 1.0; }
        if is_key_down(Key::S) { dir.y += 1.0; }

        game.pos += dir.normalize() * game.speed * dt();

        clear(hex(0x0a0f18));
        draw_circle(game.pos.x, game.pos.y, 24.0, SKYBLUE);
    });
}
```

自定义窗口、后端和抗锯齿：

```rust
use cici::*;

fn main() {
    let config = Config::default()
        .with_title("My Game")
        .with_size(1280, 720)
        .with_vsync(true)
        .with_backend(Backend::Vulkan)
        .with_antialiasing(AntiAliasing::Sdf)
        .with_culling(true)
        .with_max_instances(131_072);

    cici::run_with(config, || {
        clear_background(BLACK);
        // 绘制...
    });
}
```

后端默认是 `Backend::Auto`。也可以在运行时通过环境变量覆盖：

```powershell
$env:CICI_BACKEND = "vulkan"   # auto | vulkan | opengl | dx12 | metal
cargo run
```

启动后会打印实际使用的后端与适配器：

```text
[cici] backend=Vulkan adapter="..." driver="..."
```

## 示例

```bash
cargo run --example shapes
cargo run --example text
cargo run --example input
cargo run --example camera
cargo run --example bunnies
cargo run --example audio
cargo run --example features
cargo run --example three_d
cargo run --example async_main
cargo run --example snake
```

| 示例 | 内容 |
| --- | --- |
| `shapes` | 矩形、圆角矩形、圆、线、多边形、旋转与文字 |
| `text` | 多行文本、字形、测量、输入回显 |
| `input` | 键鼠、滚轮、修饰键 |
| `camera` | 2D 相机平移 / 缩放 / 旋转，世界层与 HUD 层 |
| `bunnies` | 15000 个精灵的批处理性能演示 |
| `audio` | 音效与音乐播放 |
| `features` | 纹理、裁剪、视口、UI、RenderTarget |
| `three_d` | Camera3D、立方体、球体、平面、3D 线段 |
| `async_main` | `#[cici::main]` + `next_frame().await` |
| `snake` | 完整贪吃蛇：网格、食物、碰撞、计分、暂停与重开 |

## 平台支持

| 平台 | 后端 | 状态 |
| --- | --- | --- |
| Windows | DirectX 12 / Vulkan / OpenGL | 已验证 |
| Linux | Vulkan / OpenGL（X11 / Wayland） | 支持 |
| macOS | Metal | 支持 |
| 浏览器（wasm32） | WebGPU，WebGL 回退 | 可编译，需 wasm-bindgen |
| Android | Vulkan / OpenGL ES | 可编译，使用 `run_android` |
| iOS | Metal | 静态库入口 |

Linux 桌面需要窗口与音频运行库：

```bash
sudo apt install pkg-config libxkbcommon-dev libwayland-dev libasound2-dev
```

## 文档

- [在线文档](https://chcat1320.github.io/cici/)
- [快速开始](docs/guide/getting-started.md)
- [示例与截图](docs/guide/examples.md)
- [API 速查](docs/api/graphics.md)

本地生成 API 文档：

```bash
cargo doc --open
```

## 许可证

本项目采用 **MIT OR Apache-2.0** 双许可证，详见 [LICENSE-MIT](LICENSE-MIT) 与 [LICENSE-APACHE](LICENSE-APACHE)。

音频后端 [sasa](https://github.com/Mivik/sasa) 使用其上游许可证；将其用于商业项目前，请确认上游项目的许可条款。
