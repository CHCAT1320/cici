use std::sync::Arc;

use crate::renderer::MaterialInner;
use crate::Result;

/// A custom WGSL fragment shader with an optional uniform block.
///
/// The fragment source is appended to cici's vertex/helper shader. It must
/// define:
///
/// ```wgsl
/// @fragment
/// fn fs_main(input: VsOut) -> @location(0) vec4<f32> { ... }
/// ```
///
/// `VsOut`, `g`, `tex`, `samp`, `fill_coverage` and the other shader helpers
/// are available. Uniform data is bound at `@group(1) @binding(0)` and limited
/// to 256 bytes.
#[derive(Clone)]
pub struct Material {
    pub(crate) inner: Arc<MaterialInner>,
}

impl Material {
    pub fn new(fragment: impl AsRef<str>, uniforms: &[u8]) -> Result<Self> {
        crate::api::with_graphics(|g| g.create_material(fragment.as_ref(), uniforms))
            .ok_or_else(|| crate::msg("Material::new must be called inside a cici frame"))?
    }

    pub fn set_uniforms(&self, data: &[u8]) -> Result<()> {
        self.inner.set_uniforms(data)
    }
}

impl std::fmt::Debug for Material {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Material").finish_non_exhaustive()
    }
}
