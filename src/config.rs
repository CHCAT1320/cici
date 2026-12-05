use crate::color::Color;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AntiAliasing {
    /// Disable both SDF coverage smoothing and multisampling.
    None,
    /// Analytic coverage from the SDF shaders (default).
    #[default]
    Sdf,
    /// SDF coverage plus a 4x multisampled render target.
    Msaa4,
}

impl AntiAliasing {
    pub fn sample_count(self) -> u32 {
        match self {
            AntiAliasing::Msaa4 => 4,
            AntiAliasing::None | AntiAliasing::Sdf => 1,
        }
    }

    pub fn sdf_enabled(self) -> bool {
        !matches!(self, AntiAliasing::None)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Backend {
    #[default]
    Auto,
    Vulkan,
    OpenGl,
    Metal,
    Dx12,
}

impl Backend {
    pub fn name(self) -> &'static str {
        match self {
            Backend::Auto => "auto",
            Backend::Vulkan => "vulkan",
            Backend::OpenGl => "opengl",
            Backend::Metal => "metal",
            Backend::Dx12 => "dx12",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
    pub fullscreen: bool,
    pub vsync: bool,
    pub backend: Backend,
    pub clear_color: Color,
    pub max_instances: usize,
    pub anti_aliasing: AntiAliasing,
    pub pixel_perfect: bool,
    pub culling: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            title: "cici".to_string(),
            width: 960,
            height: 640,
            resizable: true,
            fullscreen: false,
            vsync: true,
            backend: Backend::Auto,
            clear_color: Color::from_hex(0x1a1a24),
            max_instances: 65_536,
            anti_aliasing: AntiAliasing::Sdf,
            pixel_perfect: false,
            culling: true,
        }
    }
}

impl Config {
    pub fn new(title: impl Into<String>, width: u32, height: u32) -> Self {
        Self {
            title: title.into(),
            width,
            height,
            ..Default::default()
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn with_size(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn with_resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    pub fn with_fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    pub fn with_vsync(mut self, vsync: bool) -> Self {
        self.vsync = vsync;
        self
    }

    pub fn with_backend(mut self, backend: Backend) -> Self {
        self.backend = backend;
        self
    }

    pub fn with_clear_color(mut self, color: Color) -> Self {
        self.clear_color = color;
        self
    }

    pub fn with_max_instances(mut self, max_instances: usize) -> Self {
        self.max_instances = max_instances.max(1024);
        self
    }

    pub fn with_antialiasing(mut self, anti_aliasing: AntiAliasing) -> Self {
        self.anti_aliasing = anti_aliasing;
        self
    }

    pub fn with_pixel_perfect(mut self, pixel_perfect: bool) -> Self {
        self.pixel_perfect = pixel_perfect;
        self
    }

    pub fn with_culling(mut self, culling: bool) -> Self {
        self.culling = culling;
        self
    }
}
