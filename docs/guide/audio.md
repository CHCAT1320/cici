# 音频

cici 提供低延迟音频播放，支持 WAV / MP3 / AAC / FLAC / OGG。

以下示例直接使用全局音频函数。

## 初始化

音频是**惰性初始化**的：第一次调用 `with_audio(...)` 或任何 `load_*` 方法时才会打开设备。没有音频设备时会返回错误并降级，图形部分不受影响。

```rust
if let Some(latency_ms) = with_audio(|audio| audio.latency() * 1000.0) {
    // ...
}
```

## 加载与播放音效

```rust
// 桌面端：从文件加载
let mut beep = load_sound("assets/beep.wav")?;

// 所有平台：从内存字节加载
let mut beep = load_sound_from_bytes(&wav_bytes)?;

beep.play()?;            // 音量 1.0
beep.play_volume(0.7)?;  // 指定音量
```

`Sound` 支持同时触发多次播放（默认 64 个并发槽位）；槽位满时 `play` 返回错误。`Sound::length()` 返回音频时长（秒）。

## 背景音乐

```rust
let params = MusicParams {
    loop_mix_time: 0.1, // >= 0 时循环，并做 0.1s 的衔接混合
    ..Default::default()
};

let mut bgm = load_music_with("assets/bgm.ogg", params)?;
// 或
let mut bgm = load_music_from_bytes_with(&ogg_bytes, params)?;

bgm.play()?;
bgm.set_volume(0.6)?;
```

`Music` 提供：

| 方法 | 说明 |
| --- | --- |
| `play()` | 播放/恢复 |
| `pause()` | 暂停 |
| `is_paused()` | 是否暂停 |
| `set_volume(v)` | 设置音量 |
| `seek(secs)` | 跳转到指定秒数 |
| `position()` | 当前播放位置（秒） |
| `length()` | 总时长（秒） |
| `set_low_pass(v)` | 低通滤波系数 |
| `fade_in(secs)` | 淡入 |
| `fade_out(secs)` | 淡出 |

`MusicParams` 字段：

| 字段 | 默认值 | 说明 |
| --- | --- | --- |
| `loop_mix_time` | `-1.0` | 小于 0 不循环；大于等于 0 时循环并混合该时长 |
| `amplifier` | `1.0` | 初始音量 |
| `playback_rate` | `1.0` | 播放速率 |
| `command_buffer_size` | `16` | 控制命令缓冲大小 |

## 总音量与变调

```rust
set_master_volume(0.8);
let volume = master_volume();

let mut music = load_music_with("assets/bgm.ogg", MusicParams {
    playback_rate: 1.25, // 载入时变调/变速
    ..Default::default()
})?;
```

`Music::set_volume` 与音效 `play_volume` 会乘以总音量；`playback_rate` 在载入时生效。

## 支持格式

支持 **WAV / MP3 / AAC / FLAC / OGG**。纹理加载支持 **PNG / JPEG / GIF / BMP / TGA / WebP / TIFF**。

## 设备恢复

```rust
with_audio(|audio| audio.recover_if_needed());
```

设备切换或丢失后可以调用 `recover_if_needed` 重启输出流。

## 完整示例

音频示例用代码生成 WAV（正弦波与琶音），无需外部素材：

```bash
cargo run --example audio
```

- `Space` 播放一次 beep。
- `M` 播放/暂停音乐。
- 界面显示音频延迟、音乐位置与总时长。

## Web / 移动端

- 浏览器受自动播放策略限制：音频需要在用户交互之后启动。音频仍是惰性初始化，可在第一次点击/按键后加载并播放。
- Web 端没有文件系统，使用 `load_sound_from_bytes` / `load_music_from_bytes`；字节可由 `fetch` 等方式获得后传入。
- Android 使用 AAudio 后端，入口请使用 `run_android`。
- iOS 使用 CoreAudio 后端，通过静态库入口调用 `run`。

::: warning 依赖授权
使用音频依赖前，请确认其上游授权。
:::
