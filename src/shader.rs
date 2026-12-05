//! Shader language helpers.
//!
//! cici's [`Material`](crate::Material) uses WGSL, which is the only language
//! portable across Vulkan, DX12, Metal, WebGPU and WebGL. This module converts
//! GLSL to WGSL or SPIR-V with naga so the result can be used with raw wgpu
//! pipelines via [`on_render_pass`](crate::on_render_pass).

use naga::back::{spv, wgsl};
use naga::front::glsl;
use naga::valid::{Capabilities, ValidationFlags, Validator};
use naga::ShaderStage as NagaStage;

use crate::{msg, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage {
    Vertex,
    Fragment,
    Compute,
}

impl From<ShaderStage> for NagaStage {
    fn from(stage: ShaderStage) -> Self {
        match stage {
            ShaderStage::Vertex => NagaStage::Vertex,
            ShaderStage::Fragment => NagaStage::Fragment,
            ShaderStage::Compute => NagaStage::Compute,
        }
    }
}

fn parse_glsl(source: &str, stage: ShaderStage) -> Result<(naga::Module, naga::valid::ModuleInfo)> {
    let mut frontend = glsl::Frontend::default();
    let options = glsl::Options::from(NagaStage::from(stage));
    let module = frontend
        .parse(&options, source)
        .map_err(|errors| msg(format!("GLSL parse failed: {errors:?}")))?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .map_err(|err| msg(format!("GLSL validation failed: {err:?}")))?;
    Ok((module, info))
}

/// Converts a complete GLSL shader to WGSL.
pub fn glsl_to_wgsl(source: &str, stage: ShaderStage) -> Result<String> {
    let (module, info) = parse_glsl(source, stage)?;
    wgsl::write_string(&module, &info, wgsl::WriterFlags::EXPLICIT_TYPES)
        .map_err(|err| msg(format!("WGSL output failed: {err:?}")))
}

/// Converts a complete GLSL shader to SPIR-V words.
pub fn glsl_to_spirv(source: &str, stage: ShaderStage) -> Result<Vec<u32>> {
    let (module, info) = parse_glsl(source, stage)?;
    spv::write_vec(&module, &info, &spv::Options::default(), None)
        .map_err(|err| msg(format!("SPIR-V output failed: {err:?}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glsl_fragment_to_wgsl() {
        let source = r#"
#version 450
layout(location = 0) in vec2 uv;
layout(location = 0) out vec4 out_color;
void main() {
    out_color = vec4(uv, 0.0, 1.0);
}
"#;
        let wgsl = glsl_to_wgsl(source, ShaderStage::Fragment).unwrap();
        assert!(wgsl.contains("fn main"));
    }
}
