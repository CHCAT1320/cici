# WebGPU / WASM

Web 目标使用 `wasm32-unknown-unknown`：

- 默认 `Backend::Auto` 优先浏览器 **WebGPU**。
- WebGPU 不可用时回退到 **WebGL**。
- 音频使用 WebAudio；受浏览器自动播放策略限制，需要用户交互后才能发声。

## 构建步骤

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --example web --target wasm32-unknown-unknown

# 安装与 wasm-bindgen 版本匹配的 CLI
cargo install wasm-bindgen-cli

# 生成 JS 胶水（输出目录可自定义）
wasm-bindgen --target web --out-dir <输出目录> <构建生成的>.wasm

# 启动静态服务器
python -m http.server 8080 -d <输出目录>
```

打开 `http://localhost:8080`。需要支持 WebGPU 的 Chrome / Edge；不支持时会自动回退 WebGL。

页面加载逻辑：

```html
<script type="module">
  import init from "./pkg/web.js";
  await init();
</script>
```

## 入口写法

浏览器入口使用 `#[wasm_bindgen(start)]`，其余写法与桌面端一致：

```rust
#[cfg(target_family = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(target_family = "wasm")]
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();

    cici::run_with(
        Config::default().with_title("cici web").with_size(960, 640),
        || {
            clear_background(hex(0x0b1020));
            draw_text("cici on WebGPU", 24.0, 24.0, 36.0, WHITE);
        },
    );
}
```

`cici::run` 在 Web 上启动浏览器帧循环；初始化是异步的，不需要额外执行器。

## 确认后端

```rust
backend_name();   // "WebGPU" / "OpenGL / WebGL"
adapter_name();   // 浏览器返回的适配器名称
```

启动日志也会打印实际后端，可在浏览器控制台查看。

## Web 端限制

- 没有 `std::fs`：`load_texture` / `load_sound` / `load_font` 等路径接口不可用，使用 `*_from_bytes`。
- 音频需要用户交互后才能启动（浏览器自动播放策略）。
- WebGPU 的软件/硬件支持取决于浏览器与 GPU；不支持时自动回退 WebGL。
- 建议使用本地 HTTP 服务访问，不要直接 `file://` 打开。
