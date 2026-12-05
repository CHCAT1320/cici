# 常见问题

## 支持 WebGPU 吗？

支持。`Backend::Auto` 会优先选择 WebGPU，不可用时回退 WebGL；原生端会自动选择 Vulkan / DX12 / Metal / OpenGL。

## wgpu 也支持吗？

支持。可以通过 `wgpu_device()`、`wgpu_queue()`、`surface_format()` 以及 `cici::wgpu` 混写自定义 wgpu 代码。

## 跨平台吗？

桌面（Windows / Linux / macOS）、浏览器 wasm32、Android 均已支持；iOS 支持静态库接入。详见[跨平台与后端](/guide/platforms)。

## 拖动窗口会卡死？

不会。Windows 下拖动或缩放窗口时仍会持续出帧。

## 中文显示不出来？

内置字体不包含 CJK 字形。加载一个中文字体并设为默认：

```rust
let cjk = load_font_from_bytes(cjk_ttf)?;
set_default_font(cjk);
```

## Web 上没有声音？

浏览器要求音频在用户交互之后启动。音频是惰性初始化的，请确保在点击/按键之后再加载并播放音频。

## 支持 3D 吗？

支持。提供 `Camera3D`、深度缓冲、立方体/球体/平面/3D 线段，以及带法线与 UV 的 OBJ 模型。详见 [3D](/guide/3d)。

## 能插入自己的 wgpu 渲染吗？

可以创建自定义纹理、缓冲、计算管线和离屏渲染。用 `on_render_pass` 插入自定义 pass，或先用 `RenderTarget` 离屏绘制，再通过 `draw_texture` 合成。

## 纹理加载失败？

`load_texture` / `load_texture_from_bytes` 支持 **PNG / JPEG / GIF / BMP / TGA / WebP / TIFF**。其它格式请先转换为 RGBA8，再使用 `create_texture(width, height, &rgba)`。

## 为什么绘制调用变多了？

渲染按纹理与材质分批。频繁切换纹理会增加批次；尽量使用图集，或把同一纹理的图元集中绘制。`batch_count()` 和 `draw_calls()` 可用于观察。

## 如何设置窗口标题、全屏或读取窗口句柄？

启动时使用 `Config::with_title` / `with_fullscreen`；运行时可以使用：

```rust
set_title("new title");
set_fullscreen(true);
set_window_size(1280.0, 720.0);
set_pixel_perfect(true);
```

`window()` 可取得原始 winit 窗口。

## 音频依赖的授权？

使用音频依赖前，请确认其上游授权。cici 采用 MIT OR Apache-2.0。
