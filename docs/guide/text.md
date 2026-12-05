# 文本

以下示例直接使用全局函数；需要直接操作 `Graphics` 时再用 `run_graphics`。

## 绘制文本

```rust
draw_text("Hello, cici!", 40.0, 40.0, 48.0, WHITE);
```

参数依次是：文本、x、y、字号、颜色。`y` 表示文本行的顶部。

支持多行与制表符：

```rust
draw_text(
    "第一行\n第二行\t这里会展开为四个空格",
    40.0,
    100.0,
    24.0,
    SKYBLUE,
);
```

## 测量文本

```rust
let m = measure_text("Hello", 32.0);
draw_rectangle_lines(40.0, 200.0, m.width, m.height, 1.0, WHITE);
```

`TextMeasure` 包含 `width` 与 `height`。多行文本取最宽行作为宽度。

## 高级参数

```rust
let font = load_font("assets/NotoSansSC-Regular.ttf")?;

draw_text_ex(
    "自定义字体",
    40.0,
    300.0,
    TextParams {
        font_size: 36.0,
        color: GOLD,
        font: Some(font),
        ..Default::default()
    },
);
```

`TextParams` 还支持 `font_scale`、`font_scale_aspect`（横向比例）、`rotation`（弧度）和 `letter_spacing`（像素）。

`TextParams` 默认值：`font_size = 32.0`、`color = WHITE`、`font = None`（使用默认字体）、`font_scale = 1.0`、`font_scale_aspect = 1.0`、`rotation = 0.0`、`letter_spacing = 0.0`。

相同文本、字号、横向比例与字距会复用布局缓存；超过上限或字形图集重建时自动清理。

## 字体来源

- 桌面端启动时按平台搜索系统字体（Windows 的 Segoe UI / Arial，macOS 的 Helvetica / Arial，Linux 的 DejaVu / Liberation / Noto）。
- 找不到系统字体时回退到内置的 DejaVu Sans。
- Web 端直接使用内置字体。
- 内置字体只覆盖拉丁、希腊、西里尔等字符；**显示中文需要加载 CJK 字体**：

```rust
let cjk = load_font_from_bytes(cjk_ttf_bytes)?;
set_default_font(cjk);
```

`load_font` 仅在桌面端可用；`load_font_from_bytes` 在所有平台可用。

## 字形缓存

文本渲染使用 fontdue + 字形图集：

- 字形按 `(字符, 字号)` 缓存，首次绘制时栅格化并上传到图集。
- 图集满时会自动重建，已绘制的图元不受影响。
- 大字号与频繁变化的字号会增加图集压力，建议使用有限的字号集合。

## 与相机一起使用

文本与其它图元一样会被当前相机变换：

```rust
set_camera(Camera2D::new(Vec2::new(400.0, 300.0)).with_zoom(1.5));
draw_text("world space", 350.0, 300.0, 24.0, WHITE);

set_default_camera();
draw_text("HUD", 20.0, 20.0, 24.0, LIME);
```
