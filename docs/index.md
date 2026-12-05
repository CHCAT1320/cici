---
layout: home

hero:
  name: cici
  text: 简单、强力、跨平台的 Rust 游戏库
  tagline: 一套实例化 2D 渲染管线，wgpu 驱动 Vulkan / OpenGL / DX12 / Metal / WebGPU，并内置低延迟音频。
  image:
    src: /logo.svg
    alt: cici
  actions:
    - theme: brand
      text: 快速开始
      link: /guide/getting-started
    - theme: alt
      text: 查看示例
      link: /guide/examples

features:
  - title: 一个管线搞定 2D
    details: 矩形、圆角矩形、圆、线、三角形、多边形、纹理和文字全部走 GPU 实例化批处理；抗锯齿可选 SDF 或 SDF + 4x MSAA。
  - title: 后端自动选择
    details: Windows 上可选 DX12 / Vulkan / OpenGL；Linux 用 Vulkan / OpenGL；macOS 用 Metal；浏览器使用 WebGPU 并回退 WebGL。
  - title: 极简 API
    details: 一个 cici::run 加一个闭包即可开局；需要状态时用 run_state；绘制、输入、时间、相机、音频都有全局函数。
  - title: 低延迟音频
    details: 集成 sasa + cpal + symphonia，支持 WAV / MP3 / AAC / FLAC / OGG，Sfx 与 Music 开箱即用。
  - title: 跨平台
    details: 桌面三平台、浏览器 wasm32、Android 入口均已接入；iOS 提供 staticlib 接入方式，CI 覆盖多目标编译。
  - title: 纹理、离屏与截图
    details: Image 读写像素、PNG 编解码、每纹理 Nearest/Linear 与平铺模式；RenderTarget 离屏渲染，read_texture 直接读回截图。
  - title: 即时 UI 与 3D
    details: 内置窗口、按钮、复选框、滑杆、文本输入；Camera3D 与立方体、球体、平面、3D 线段图元。
  - title: wgpu 互操作
    details: 公开 wgpu::Device / Queue / SurfaceFormat 与 pub use wgpu，支持 on_render_pass 插入自定义管线。
---

## 几行代码起步

```rust
use cici::*;

fn main() {
    cici::run(|| {
        clear_background(RED);

        draw_line(40.0, 40.0, 100.0, 200.0, 15.0, BLUE);
        draw_rectangle(screen_width() / 2.0 - 60.0, 100.0, 120.0, 60.0, GREEN);

        draw_text("Hello, cici!", 20.0, 20.0, 30.0, DARKGRAY);
    });
}
```

## 为什么是 cici

- **批处理渲染**：所有图元共享一条实例化管线，几千个精灵通常只需要一次 draw call。
- **逻辑像素坐标**：绘制坐标与输入都按逻辑像素处理，HiDPI 屏幕自动适配。
- **相机即状态**：`Camera2D` 支持平移、缩放、旋转，并且一帧内可以切换世界层与 HUD 层。
- **字体开箱可用**：桌面优先加载系统字体，找不到时回退到内置字体；Web 端直接使用内置字体。
- **失败不拖垮图形**：没有音频设备时音频自动降级，渲染照常运行。
