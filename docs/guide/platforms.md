# 跨平台与后端

## 支持矩阵

| 平台 | 渲染后端 | 窗口/输入 | 音频 | 状态 |
| --- | --- | --- | --- | --- |
| Windows | DirectX 12 / Vulkan / OpenGL | winit | cpal (WASAPI) | 实机验证 |
| Linux | Vulkan / OpenGL (X11 / Wayland) | winit | cpal (ALSA) | 代码与 CI 覆盖 |
| macOS | Metal | winit | cpal (CoreAudio) | 代码与 CI 覆盖 |
| 浏览器 wasm32 | WebGPU，回退 WebGL | winit web | cpal (WebAudio) | 构建验证 |
| Android | Vulkan / OpenGL ES | winit + android-activity | cpal (AAudio) | 交叉编译检查 |
| iOS | Metal | winit iOS | cpal (CoreAudio) | staticlib 接入 |

后端由 `Backend::Auto` 自动选择，也可以用 `Config::with_backend` 固定：

```rust
Config::default().with_backend(Backend::Vulkan)
```

原生平台还支持环境变量：

```powershell
$env:CICI_BACKEND = "vulkan"   # auto | vulkan | opengl | dx12 | metal
```

运行时查询：

```rust
backend_name();   // "Vulkan" / "OpenGL / WebGL" / "Metal" / ...
adapter_name();
```

## Linux 构建依赖

```bash
sudo apt install pkg-config libxkbcommon-dev libwayland-dev libasound2-dev
```

## Android

需要以 `cdylib` 构建，并使用 `run_android` / `run_state_android`：

```toml
[lib]
crate-type = ["cdylib"]
```

```rust
use cici::winit::platform::android::activity::AndroidApp;

#[no_mangle]
pub fn android_main(app: AndroidApp) {
    cici::run_android(
        Config::default().with_title("cici android"),
        app,
        || {
            clear_background(hex(0x0a0f18));
            draw_text("cici on Android", 24.0, 40.0, 32.0, WHITE);
        },
    );
}
```

需要 Android 构建工具（如 `cargo-apk`、`xbuild` 或自定义 Gradle 集成）提供 `android_main` 入口。挂起/恢复时 cici 会释放并重建 GPU 资源。

## iOS

以 `staticlib` 构建，并在导出的启动函数中调用 `run`：

```rust
#[no_mangle]
pub extern "C" fn start_winit_app() {
    cici::run(|| {
        clear_background(BLACK);
        draw_text("cici on iOS", 24.0, 40.0, 32.0, WHITE);
    });
}
```

在 Xcode 工程中调用该入口（winit 的 `start_winit_app` 模式）。`Suspended` / `Resumed` 会触发设备重建。

## 坐标与 DPI

- 所有绘制、鼠标坐标使用逻辑像素。
- 窗口按系统 DPI 缩放；`dpi_scale()` 可读取缩放系数。
- Web 端逻辑尺寸同样按 `devicePixelRatio` 处理。

## 字体差异

- 桌面端优先加载系统字体。
- Web / 找不到系统字体时使用内置 DejaVu Sans。
- 中文需要自行通过 `load_font_from_bytes` 加载 CJK 字体。

## 文件与资源

| 能力 | 桌面 / 移动 | Web |
| --- | --- | --- |
| 按路径加载纹理/音频/字体 | 支持 | 不支持（无文件系统） |
| 从字节加载 | 支持 | 支持 |
| 程序生成纹理 | 支持 | 支持 |

跨平台资源建议统一使用“字节加载”接口，由宿主平台负责读取文件或网络资源。
