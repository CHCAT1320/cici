# 资源管理

## 资源目录

相对路径默认基于当前工作目录；可以统一设置资源根目录：

```rust
set_pc_assets_folder("assets");

let tex  = load_texture("player.png")?;
let font = load_font("font.ttf")?;
let data = load_file("level.json")?;
let text = load_string("readme.txt")?;
```

## 同步加载

| 资源 | 函数 |
| --- | --- |
| 纹理 | `load_texture` / `load_texture_from_bytes` |
| 字体 | `load_font` / `load_font_from_bytes` |
| 音效 | `load_sound` / `load_sound_from_bytes` |
| 音乐 | `load_music` / `load_music_with` / `load_music_from_bytes` |
| 文件 | `load_file` / `load_string` |
| 模型 | `load_model` / `load_model_from_bytes` |

## 异步加载

```rust
let texture = load_texture_async("assets/player.png").await?;
let font = load_font_async("assets/font.ttf").await?;
let sound = load_sound_async("assets/hit.wav").await?;
let music = load_music_async("assets/bgm.ogg").await?;
```

桌面端读取本地文件，Web 端使用 `fetch`。可以在 `#[cici::main]` 或协程中直接 `.await`。

## Web 平台

浏览器没有文件系统，路径加载函数不可用；请使用 `*_from_bytes`，或使用会走 `fetch` 的 `*_async` 函数。音频仍需要用户交互后才能开始播放。
