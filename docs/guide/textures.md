# 纹理与图像

## Image

`Image` 是 CPU 端 RGBA8 图像，可用于生成纹理、读像素或保存截图。

```rust
let mut image = Image::new(64, 64, SKYBLUE);
image.set_pixel(0, 0, RED);
image.fill(GRAY);
image.flip_x();
image.flip_y();

let resized = image.resize(128, 128)?;
let png: Vec<u8> = resized.to_png()?;
resized.export_png("out.png")?;
```

从文件或内存加载（PNG / JPEG / GIF / BMP / TGA / WebP / TIFF）：

```rust
let image = Image::from_file("assets/icon.png")?;
let image = Image::from_bytes(&png_bytes)?;
```

上传为纹理：

```rust
let texture = texture_from_image(&image);
```

## 纹理图集

把多张小图打包到一张纹理，可以显著减少批次与状态切换：

```rust
let mut builder = AtlasBuilder::new(1024, 1024);
let player = builder.add(&player_image)?;
let enemy = builder.add(&enemy_image)?;
let atlas = builder.build()?;

atlas.draw(player, 40.0, 40.0, WHITE);
atlas.draw(enemy, 120.0, 40.0, WHITE);
```

`AtlasBuilder` 使用简单货架打包，带 1px 间距；空间不足时 `add` 返回 `None`。

## 过滤器与包裹

```rust
texture.set_filter(FilterMode::Nearest);   // 像素画
texture.set_wrap(WrapMode::Repeat);        // 平铺
texture.set_wrap(WrapMode::MirrorRepeat);
```

默认是 `FilterMode::Linear` + `WrapMode::ClampToEdge`。设置对之后所有绘制生效。

## 精灵参数

```rust
draw_texture_params(
    &texture,
    40.0,
    40.0,
    WHITE,
    DrawTextureParams {
        dest_size: Some(Vec2::new(128.0, 128.0)),
        source: Some(Rect::new(0.0, 0.0, 32.0, 32.0)),
        rotation: 0.3,
        flip_x: true,
        flip_y: false,
        pivot: Some(Vec2::new(64.0, 64.0)),
        ..Default::default()
    },
);
```

`pivot` 是相对目标左上角的旋转轴心，默认是目标中心。

## RenderTarget

离屏渲染：

```rust
let rt = render_target(512, 512);

set_render_target(&rt);
clear_background(hex(0x101820));
draw_circle(256.0, 256.0, 120.0, ORANGE);
clear_render_target();

// 下一帧把结果当普通纹理使用
draw_texture(rt.texture(), 40.0, 40.0, WHITE);
```

`RenderTarget` 的纹理尺寸、过滤器和包裹模式与普通纹理一致。

也可以绑定到相机：

```rust
let camera = Camera2D::at(0.0, 0.0).with_render_target(rt.clone());
set_camera(camera);
draw_scene();
set_camera(Camera2D::default());
```

## 读回像素

```rust
let image: Image = read_texture(rt.texture())?;
```

它会同步拷贝纹理到 CPU，适合截图和测试。不要在每帧对全屏纹理调用，代价较高。

## 截屏

```rust
let image = get_screen_data()?;
image.export_png("screenshot.png")?;
```

`get_screen_data` 把当前帧渲染到离屏图像并读回，同时保持屏幕显示不变。
