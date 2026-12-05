# 着色器语言

`Material` 使用 WGSL，这是唯一同时覆盖 Vulkan / DX12 / Metal / WebGPU / WebGL 的语言。

## 内置辅助

Material fragment 可以直接使用：

- `VsOut`：当前片元的插值数据
- `g`：全局 uniform（屏幕尺寸、sRGB、抗锯齿开关等）
- `tex` / `samp`：当前纹理与采样器
- `fill_coverage` / `stroke_coverage`：SDF 覆盖率
- `cross2`：二维叉积

## GLSL 转换

```rust
let wgsl = cici::shader::glsl_to_wgsl(
    glsl_source,
    cici::shader::ShaderStage::Fragment,
)?;

let spirv = cici::shader::glsl_to_spirv(
    glsl_source,
    cici::shader::ShaderStage::Fragment,
)?;
```

## 其他语言

- **WGSL**：跨全部后端，可直接用于 `Material` 或 `on_render_pass`。
- **SPIR-V**：原生后端可通过 wgpu 的 passthrough 接口使用。
- **HLSL**：D3D12 后端。
- **MetalLib / MSL**：Metal 后端。
- **GLSL**：先转换为 WGSL 或 SPIR-V，再配合自定义 wgpu 管线使用。

WebGPU 目标只接受 WGSL；后端专用语言无法跨平台。

## 使用方式

```rust
on_render_pass(|device, queue, view, encoder| {
    // 用转换后的 WGSL/SPIR-V 创建 pipeline，并渲染到 view
});
```

完整示例见 [wgpu 互操作](/api/wgpu)。Material 的用法见 [Material 自定义着色器](/guide/material)。
