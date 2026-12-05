# WebGPU / WASM

cici 使用同一套渲染器编译到 `wasm32-unknown-unknown`：

- 默认 `Backend::Auto` 优先浏览器 **WebGPU**。
- WebGPU 不可用时回退到 **WebGL**（已启用 wgpu 的 `webgl` feature）。
- 音频通过 cpal 的 WebAudio 后端；受浏览器自动播放策略限制，需要用户交互后才能发声。

## 构建步骤

```bash
rustup target add wasm32-unknown-unknown

# 1. 编译 wasm
cargo build --release --example web --target wasm32-unknown-unknown

# 2. 安装与 crate 版本匹配的 wasm-bindgen-cli（当前为 0.2.130）
cargo install wasm-bindgen-cli --version 0.2.130

# 3. 生成 JS 胶水
wasm-bindgen --target web --out-dir web/pkg \
  target/wasm32-unknown-unknown/release/examples/web.wasm

# 4. 起一个静态服务器
python -m http.server 8080 -d web
```

打开 `http://localhost:8080`。需要支持 WebGPU 的 Chrome / Edge；不支持时会自动回退 WebGL。

`web/index.html` 已经包含加载逻辑：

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

`cici::run` 在 Web 上会立即返回，事件循环由 wasm-bindgen 与浏览器回调驱动；初始化是异步的，不需要 `pollster`。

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

## CI

仓库 CI 会执行 `cargo build --example web --target wasm32-unknown-unknown` 与库的 wasm 构建，保证 Web 代码持续可编译。
