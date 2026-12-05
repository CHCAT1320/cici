# Material 自定义着色器

`Material` 用一段 WGSL fragment 为 cici 的 2D 绘制增加自定义效果。它可以使用 `VsOut`、全局 uniform `g`、纹理 `tex`、采样器 `samp` 和内置 SDF 辅助函数。

```rust
let fragment = r#"
struct Mat { tint: vec4<f32> };
@group(1) @binding(0) var<uniform> mat: Mat;

@fragment
fn fs_main(input: VsOut) -> @location(0) vec4<f32> {
    return input.color * mat.tint;
}
"#;

let mut data = Vec::new();
for value in [1.0f32, 0.6, 0.2, 1.0] {
    data.extend_from_slice(&value.to_ne_bytes());
}
let material = Material::new(fragment, &data)?;

set_material(&material);
draw_rectangle(40.0, 40.0, 160.0, 80.0, WHITE);
clear_material();
```

## 规则

- 必须定义 `fn fs_main(input: VsOut) -> @location(0) vec4<f32>`。
- uniform 绑定为 `@group(1) @binding(0)`，最多 256 字节；用 `material.set_uniforms(&bytes)` 更新。
- 纹理绑定、相机、裁剪和深度由 cici 管理。
- fragment 可以直接使用 `g`、`tex`、`samp`、`fill_coverage`、`stroke_coverage`、`cross2` 等内置辅助函数。
- 设置后对后续所有绘制生效，直到 `clear_material()` 或再次 `set_material`。

## 与 on_render_pass 的区别

`Material` 适合给精灵、形状加滤镜/调色/自定义混合逻辑；`on_render_pass` 提供完整 wgpu pass，适合后处理或接入外部渲染器。

## GLSL 与其他语言

`Material` 只接受 **WGSL**，因为 WGSL 是唯一同时覆盖 Vulkan / DX12 / Metal / WebGPU / WebGL 的语言。

需要 GLSL 时，可以用 `naga` 转换后再走 `on_render_pass`：

```rust
let wgsl = cici::shader::glsl_to_wgsl(
    glsl_source,
    cici::shader::ShaderStage::Fragment,
)?;

// 或者转成 SPIR-V（原生后端）
let spirv = cici::shader::glsl_to_spirv(
    glsl_source,
    cici::shader::ShaderStage::Fragment,
)?;
```

- 原生后端还能通过 wgpu 的 `create_shader_module_passthrough` 直接使用 SPIR-V / HLSL / MetalLib（unsafe，且不跨平台）。
- HLSL 仅适合 D3D12，MetalLib 仅适合 Metal；WebGPU 目标必须使用 WGSL。
- cici 不内置 GLSL 的 Material 接口，因为 GLSL 与 WGSL 的绑定模型不能直接复用同一套绘制接口。

更多转换细节见 [着色器语言](/api/shader)。
