# Graphics 速查

`cici::run` / `run_state` 的闭包无参数，绘制、输入、纹理、字体和音频都通过全局函数访问；只有需要原始 `&mut Graphics` 时才用 `run_graphics` / `run_state_graphics`（以及带 `_with` 的配置版）。

## 窗口与时间

| 方法 | 返回 | 说明 |
| --- | --- | --- |
| `screen_width()` | `f32` | 逻辑宽度 |
| `screen_height()` | `f32` | 逻辑高度 |
| `screen_size()` | `Vec2` | 逻辑尺寸 |
| `dpi_scale()` | `f32` | DPI 缩放 |
| `window()` | `Arc<winit::window::Window>` | 原始窗口 |
| `set_title(&str)` | `()` | 设置标题 |
| `dt()` | `f32` | 本帧时间步长（秒） |
| `elapsed()` / `time()` | `f32` | 启动至今（秒） |
| `frame_count()` | `u64` | 帧计数 |
| `fps()` | `f32` | 平滑 FPS |
| `backend_name()` | `&'static str` | 实际后端名称 |
| `adapter_name()` | `String` | 适配器名称 |

## 清除与相机

| 方法 | 说明 |
| --- | --- |
| `clear(Color)` / `clear_background(Color)` | 设置本帧清屏色 |
| `set_camera(Camera2D)` | 使用 2D 相机 |
| `set_default_camera()` | 恢复屏幕坐标 |
| `camera()` | `Option<&Camera2D>` |

## 输入

| 方法 | 说明 |
| --- | --- |
| `input()` | `&InputState` |
| `is_key_down(Key)` / `is_key_pressed(Key)` / `is_key_released(Key)` | 键盘 |
| `is_mouse_button_down(MouseButton)` / `is_mouse_button_pressed(...)` / `is_mouse_button_released(...)` | 鼠标键 |
| `mouse_position()` / `mouse_x()` / `mouse_y()` | 鼠标位置 |
| `mouse_wheel()` | 本帧滚轮 |
| `typed_text()` | 本帧可打印字符 |
| `shift_down()` / `ctrl_down()` / `alt_down()` / `super_down()` | 修饰键 |

## 形状

| 方法 | 说明 |
| --- | --- |
| `draw_rectangle(x, y, w, h, color)` | 矩形 |
| `draw_rect(rect: Rect, color)` | 矩形 |
| `draw_rectangle_lines(x, y, w, h, thickness, color)` | 矩形描边 |
| `draw_rounded_rectangle(x, y, w, h, radius, color)` | 圆角矩形 |
| `draw_rounded_rectangle_lines(x, y, w, h, radius, thickness, color)` | 圆角矩形描边 |
| `draw_rectangle_rotated(x, y, w, h, rotation, color)` | 旋转矩形 |
| `draw_rounded_rectangle_rotated(x, y, w, h, radius, rotation, color)` | 旋转圆角矩形 |
| `draw_circle(x, y, radius, color)` | 圆 |
| `draw_circle_lines(x, y, radius, thickness, color)` | 圆环 |
| `draw_line(x1, y1, x2, y2, thickness, color)` | 圆头线段 |
| `draw_triangle(a: Vec2, b: Vec2, c: Vec2, color)` | 三角形 |
| `draw_polygon(points: &[Vec2], color)` | 凸多边形（扇形三角化） |

## 纹理

| 方法 | 说明 |
| --- | --- |
| `load_texture(path)` | 从文件加载（桌面） |
| `load_texture_from_bytes(&[u8])` | 从内存加载 PNG / JPEG |
| `create_texture(w, h, &[u8])` | 从 RGBA8 创建，长度需为 `w*h*4` |
| `texture_from_wgpu(wgpu::Texture)` | 包装自定义 wgpu 纹理 |
| `generate_texture(w, h, f)` | 程序生成，`f(x, y) -> Color` |
| `draw_texture(&Texture2D, x, y, color)` | 按原始尺寸绘制 |
| `draw_texture_ex(&Texture2D, x, y, w, h, rotation, color)` | 指定尺寸与旋转 |
| `draw_texture_rect(&Texture2D, dest: Rect, source: Rect, color)` | 源矩形（像素） |

## 文本

| 方法 | 说明 |
| --- | --- |
| `draw_text(text, x, y, size, color)` | 使用默认字体 |
| `draw_text_ex(text, x, y, TextParams)` | 高级参数 |
| `measure_text(text, size)` | `TextMeasure { width, height }` |
| `measure_text_ex(text, size, FontId)` | 指定字体测量 |
| `load_font(path)` | 从文件加载字体（桌面） |
| `load_font_from_bytes(Vec<u8>)` | 从内存加载字体 |
| `set_default_font(FontId)` | 设置默认字体 |
| `default_font()` | 当前默认字体 |

## 音频

| 方法 | 说明 |
| --- | --- |
| `audio()` | `Option<&mut Audio>`，首次调用时初始化 |
| `load_sound(path)` | 从文件加载音效（桌面） |
| `load_sound_from_bytes(&[u8])` | 从内存加载音效 |
| `load_music(path)` | 从文件加载音乐（桌面） |
| `load_music_with(path, MusicParams)` | 指定参数 |
| `load_music_from_bytes(&[u8])` | 从内存加载音乐 |
| `load_music_from_bytes_with(&[u8], MusicParams)` | 指定参数 |

## wgpu 互操作

| 方法 | 返回 |
| --- | --- |
| `wgpu_device()` | `&wgpu::Device` |
| `wgpu_queue()` | `&wgpu::Queue` |
| `surface_format()` | `wgpu::TextureFormat` |
| `texture_from_wgpu(wgpu::Texture)` | 包装成 `Texture2D` |

详见 [wgpu 互操作](/api/wgpu)。
