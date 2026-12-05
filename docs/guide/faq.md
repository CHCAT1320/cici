# 常见问题

## 支持 WebGPU 吗？

支持浏览器 WebGPU：`Backend::Auto` 会优先选择 WebGPU，不可用时回退 WebGL。原生端的 WebGPU 语义由 wgpu 实现，实际落到 Vulkan / DX12 / Metal / OpenGL。

## wgpu 也支持吗？

整个库就是基于 wgpu 构建的，不是另写了一套原始 GL/Vulkan 代码。可以通过 `wgpu_device()`、`wgpu_queue()`、`surface_format()` 以及 `cici::wgpu` 混写自定义 wgpu 代码。

## 跨平台吗？

桌面（Windows / Linux / macOS）、浏览器 wasm32、Android 均已接入；iOS 提供 staticlib 接入方式。详见[跨平台与后端](/guide/platforms)。

## 拖动窗口会卡死？

已修复。Windows 拖动/缩放窗口时 winit 会进入系统模态循环，`about_to_wait` 不再触发。cici 改为在 `RedrawRequested` 内请求下一帧，形成自维持渲染链，并对交换链重建做了合帧处理，拖动期间仍能正常出帧。

## 中文显示不出来？

内置字体不包含 CJK 字形。加载一个中文字体并设为默认：

```rust
let cjk = load_font_from_bytes(cjk_ttf)?;
set_default_font(cjk);
```

## Web 上没有声音？

浏览器要求音频在用户交互之后启动。音频是惰性初始化的，请确保在点击/按键之后再加载并播放音频。

## 支持 3D 吗？

目前是 2D 渲染器，不提供 3D 管线、深度缓冲或网格模型。可以配合自定义 wgpu 渲染做离屏 3D，再作为纹理绘制。

## 能插入自己的 wgpu 渲染吗？

可以创建自定义纹理、缓冲、计算管线、离屏渲染并使用同一个 `Device`/`Queue`。当前没有开放“帧内 RenderPass 回调”，因此自定义绘制适合离屏/计算或单独 `submit`，再通过 `draw_texture` 合成。

## 纹理加载失败？

`load_texture` / `load_texture_from_bytes` 只解码 **PNG / JPEG**。其它格式请先转换为 RGBA8，再使用 `create_texture(width, height, &rgba)`。

## 为什么 draw call 变多了？

渲染器按纹理分批。频繁在多个纹理之间切换会产生多个批次；尽量使用图集或把同一纹理的图元集中绘制。

## 如何设置窗口标题、全屏或读取窗口句柄？

启动时使用 `Config::with_title` / `with_fullscreen`；运行时可以拿到原始 winit 窗口：

```rust
set_title("new title");
set_fullscreen(true);
```

## 音频依赖的授权？

`sasa` 仓库目前未附带 LICENSE 文件，商用前请确认上游授权。cici 代码本身为 MIT OR Apache-2.0。
