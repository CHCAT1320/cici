use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use bytemuck::{Pod, Zeroable};

use crate::color::Color;
use crate::config::{Backend, Config};
use crate::texture::{FilterMode, WrapMode};
use crate::{msg, Result};

const SHADER_COMMON: &str = include_str!("shader_common.wgsl");
const SHADER_FRAGMENT: &str = include_str!("shader_fragment.wgsl");
const SPRITE_SHADER: &str = include_str!("sprite.wgsl");
const MATERIAL_UNIFORM_BYTES: u64 = 256;
const INSTANCE_BYTES: u64 = 108;
const SPRITE_BYTES: u64 = 68;

pub(crate) const KIND_TEXTURE: f32 = 0.0;
pub(crate) const KIND_ROUND_RECT: f32 = 1.0;
pub(crate) const KIND_CIRCLE: f32 = 2.0;
pub(crate) const KIND_TRIANGLE: f32 = 3.0;
pub(crate) const KIND_ELLIPSE: f32 = 4.0;
pub(crate) const KIND_TEXTURED_TRIANGLE: f32 = 5.0;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct SpriteInstance {
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub uv0: [f32; 2],
    pub uv1: [f32; 2],
    pub color: [f32; 4],
    pub rotation: f32,
    pub clip: [f32; 4],
}

impl SpriteInstance {
    pub(crate) fn new(
        center: [f32; 2],
        size: [f32; 2],
        uv0: [f32; 2],
        uv1: [f32; 2],
        color: [f32; 4],
        rotation: f32,
        clip: [f32; 4],
    ) -> Self {
        Self {
            center,
            size,
            uv0,
            uv1,
            color,
            rotation,
            clip,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchKind {
    Full,
    Sprite,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DepthMode {
    None,
    Ignore,
    Test,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Globals {
    pub row0: [f32; 4],
    pub row1: [f32; 4],
    pub params: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Instance {
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub uv0: [f32; 2],
    pub uv1: [f32; 2],
    pub color: [f32; 4],
    pub radius: f32,
    pub kind: f32,
    pub border: f32,
    pub rotation: f32,
    pub clip: [f32; 4],
    pub depth: f32,
    pub tri_uv0: [f32; 2],
    pub tri_uv1: [f32; 2],
    pub tri_uv2: [f32; 2],
}

pub(crate) struct GpuTexture {
    pub width: u32,
    pub height: u32,
    pub id: u64,
    pub bind_group: Mutex<wgpu::BindGroup>,
    sampler: Mutex<wgpu::Sampler>,
    view: wgpu::TextureView,
    settings: Mutex<(FilterMode, WrapMode)>,
    dirty: AtomicBool,
    depth_view: Option<wgpu::TextureView>,
    texture: wgpu::Texture,
}

impl GpuTexture {
    pub(crate) fn wgpu_texture(&self) -> &wgpu::Texture {
        &self.texture
    }

    pub(crate) fn settings(&self) -> (FilterMode, WrapMode) {
        *self.settings.lock().unwrap()
    }

    pub(crate) fn set_filter(&self, filter: FilterMode) {
        self.settings.lock().unwrap().0 = filter;
        self.dirty.store(true, Ordering::Release);
    }

    pub(crate) fn set_wrap(&self, wrap: WrapMode) {
        self.settings.lock().unwrap().1 = wrap;
        self.dirty.store(true, Ordering::Release);
    }

    pub(crate) fn upload(&self, queue: &wgpu::Queue, x: u32, y: u32, w: u32, h: u32, data: &[u8]) {
        if w == 0 || h == 0 {
            return;
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }
}

struct Batch {
    kind: BatchKind,
    clip: bool,
    texture: Arc<GpuTexture>,
    material: Option<Arc<MaterialInner>>,
    depth: bool,
    start: u32,
    count: u32,
}

pub(crate) struct MaterialInner {
    pub pipeline: wgpu::RenderPipeline,
    pub target_pipeline: wgpu::RenderPipeline,
    pub pipeline_2d: wgpu::RenderPipeline,
    pub target_pipeline_2d: wgpu::RenderPipeline,
    pub pipeline_2d_depth: wgpu::RenderPipeline,
    pub target_pipeline_2d_depth: wgpu::RenderPipeline,
    pub bind_group: wgpu::BindGroup,
    buffer: wgpu::Buffer,
    queue: wgpu::Queue,
}

impl MaterialInner {
    pub(crate) fn set_uniforms(&self, data: &[u8]) -> Result<()> {
        if data.len() as u64 > MATERIAL_UNIFORM_BYTES {
            return Err(msg(format!(
                "material uniforms exceed {MATERIAL_UNIFORM_BYTES} bytes"
            )));
        }
        let mut padded = [0u8; MATERIAL_UNIFORM_BYTES as usize];
        padded[..data.len()].copy_from_slice(data);
        self.queue.write_buffer(&self.buffer, 0, &padded);
        Ok(())
    }
}

type RenderPassCallback = Box<
    dyn FnOnce(
        &wgpu::Device,
        &wgpu::Queue,
        &wgpu::TextureView,
        &mut wgpu::CommandEncoder,
    ),
>;

pub(crate) struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    pipeline_2d: wgpu::RenderPipeline,
    pipeline_2d_depth: wgpu::RenderPipeline,
    target_pipeline: wgpu::RenderPipeline,
    target_pipeline_2d: wgpu::RenderPipeline,
    target_pipeline_2d_depth: wgpu::RenderPipeline,
    sprite_pipeline: wgpu::RenderPipeline,
    sprite_pipeline_depth: wgpu::RenderPipeline,
    sprite_pipeline_noclip: wgpu::RenderPipeline,
    sprite_pipeline_noclip_depth: wgpu::RenderPipeline,
    target_sprite_pipeline: wgpu::RenderPipeline,
    target_sprite_pipeline_depth: wgpu::RenderPipeline,
    target_sprite_pipeline_noclip: wgpu::RenderPipeline,
    target_sprite_pipeline_noclip_depth: wgpu::RenderPipeline,
    globals_buffer: wgpu::Buffer,
    bind_group_layout: wgpu::BindGroupLayout,
    instance_buffers: [wgpu::Buffer; 2],
    instance_capacity: usize,
    instance_ring: usize,
    sprite_buffers: [wgpu::Buffer; 2],
    sprite_capacity: usize,
    sprite_ring: usize,
    pending: Vec<Instance>,
    sprite_pending: Vec<SpriteInstance>,
    batches: Vec<Batch>,
    material_layout: wgpu::BindGroupLayout,
    material_pipeline_layout: wgpu::PipelineLayout,
    current_material: Option<Arc<MaterialInner>>,
    current_depth: bool,
    current_clip: bool,
    pending_resize: Option<(u32, u32)>,
    white: Arc<GpuTexture>,
    next_texture_id: u64,
    srgb: bool,
    sample_count: u32,
    msaa_view: Option<wgpu::TextureView>,
    surface_depth: wgpu::TextureView,
    custom_passes: Vec<RenderPassCallback>,
    last_draw_calls: u32,
    last_batches: u32,
    last_instances: u32,
    pub adapter_info: wgpu::AdapterInfo,
}

impl Renderer {
    pub(crate) async fn new(window: Arc<winit::window::Window>, config: &Config) -> Result<Self> {
        let backend = if config.backend == Backend::Auto {
            backend_from_env().unwrap_or(Backend::Auto)
        } else {
            config.backend
        };

        #[cfg(target_family = "wasm")]
        let backends = match backend {
            Backend::OpenGl => wgpu::Backends::GL,
            _ => wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL,
        };

        #[cfg(not(target_family = "wasm"))]
        let backends = match backend {
            Backend::Auto => wgpu::Backends::all(),
            Backend::Vulkan => wgpu::Backends::VULKAN,
            Backend::OpenGl => wgpu::Backends::GL,
            Backend::Metal => wgpu::Backends::METAL,
            Backend::Dx12 => wgpu::Backends::DX12,
        };

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });

        let surface: wgpu::Surface<'static> = instance
            .create_surface(window.clone())
            .map_err(|e| msg(format!("failed to create a rendering surface: {e}")))?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .map_err(|e| {
                msg(format!(
                    "no compatible {} adapter found: {e}",
                    backend.name()
                ))
            })?;

        let adapter_info = adapter.get_info();
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("cici device"),
                required_features: wgpu::Features::empty(),
                required_limits: adapter.limits(),
                ..Default::default()
            })
            .await
            .map_err(|e| msg(format!("failed to create the GPU device: {e}")))?;

        let caps = surface.get_capabilities(&adapter);
        if caps.formats.is_empty() {
            return Err(msg("the surface reports no supported texture formats"));
        }

        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        let mut surface_config = surface
            .get_default_config(&adapter, width, height)
            .ok_or_else(|| msg("could not build a default surface configuration"))?;
        surface_config.format = choose_format(&caps);
        surface_config.present_mode = if config.vsync {
            wgpu::PresentMode::AutoVsync
        } else {
            wgpu::PresentMode::AutoNoVsync
        };
        surface.configure(&device, &surface_config);

        let srgb = surface_config.format.is_srgb();

        let sample_count = config.anti_aliasing.sample_count();
        let msaa_view = if sample_count > 1 {
            Some(create_msaa_view(
                &device,
                width,
                height,
                surface_config.format,
                sample_count,
            ))
        } else {
            None
        };
        let surface_depth = create_depth_view(&device, width, height, sample_count);

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cici bind group layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cici globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cici shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(format!(
                "{SHADER_COMMON}\n{SHADER_FRAGMENT}"
            ))),
        });

        let material_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cici material layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let material_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cici material pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout), Some(&material_layout)],
            immediate_size: 0,
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cici pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = create_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            surface_config.format,
            sample_count,
            DepthMode::Test,
        );
        let pipeline_2d = create_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            surface_config.format,
            sample_count,
            DepthMode::None,
        );
        let pipeline_2d_depth = create_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            surface_config.format,
            sample_count,
            DepthMode::Ignore,
        );
        let target_pipeline = create_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            surface_config.format,
            1,
            DepthMode::Test,
        );
        let target_pipeline_2d = create_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            surface_config.format,
            1,
            DepthMode::None,
        );
        let target_pipeline_2d_depth = create_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            surface_config.format,
            1,
            DepthMode::Ignore,
        );
        let sprite_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cici sprite shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SPRITE_SHADER)),
        });
        let sprite_pipeline = create_sprite_pipeline(
            &device,
            &pipeline_layout,
            &sprite_shader,
            surface_config.format,
            sample_count,
            DepthMode::None,
            "fs_main",
        );
        let sprite_pipeline_depth = create_sprite_pipeline(
            &device,
            &pipeline_layout,
            &sprite_shader,
            surface_config.format,
            sample_count,
            DepthMode::Ignore,
            "fs_main",
        );
        let sprite_pipeline_noclip = create_sprite_pipeline(
            &device,
            &pipeline_layout,
            &sprite_shader,
            surface_config.format,
            sample_count,
            DepthMode::None,
            "fs_main_noclip",
        );
        let sprite_pipeline_noclip_depth = create_sprite_pipeline(
            &device,
            &pipeline_layout,
            &sprite_shader,
            surface_config.format,
            sample_count,
            DepthMode::Ignore,
            "fs_main_noclip",
        );
        let target_sprite_pipeline = create_sprite_pipeline(
            &device,
            &pipeline_layout,
            &sprite_shader,
            surface_config.format,
            1,
            DepthMode::None,
            "fs_main",
        );
        let target_sprite_pipeline_depth = create_sprite_pipeline(
            &device,
            &pipeline_layout,
            &sprite_shader,
            surface_config.format,
            1,
            DepthMode::Ignore,
            "fs_main",
        );
        let target_sprite_pipeline_noclip = create_sprite_pipeline(
            &device,
            &pipeline_layout,
            &sprite_shader,
            surface_config.format,
            1,
            DepthMode::None,
            "fs_main_noclip",
        );
        let target_sprite_pipeline_noclip_depth = create_sprite_pipeline(
            &device,
            &pipeline_layout,
            &sprite_shader,
            surface_config.format,
            1,
            DepthMode::Ignore,
            "fs_main_noclip",
        );

        let instance_capacity = config.max_instances.max(1024);
        let instance_buffers = [
            make_instance_buffer(&device, instance_capacity),
            make_instance_buffer(&device, instance_capacity),
        ];
        let sprite_capacity = config.max_instances.max(1024);
        let sprite_buffers = [
            make_sprite_buffer(&device, sprite_capacity),
            make_sprite_buffer(&device, sprite_capacity),
        ];

        let white = Arc::new(create_gpu_texture(
            &device,
            &queue,
            &bind_group_layout,
            &globals_buffer,
            1,
            1,
            wgpu::TextureFormat::Rgba8Unorm,
            Some(&[255u8, 255, 255, 255]),
            0,
            "cici white",
            false,
        ));

        Ok(Self {
            device,
            queue,
            surface,
            config: surface_config,
            pipeline,
            pipeline_2d,
            pipeline_2d_depth,
            target_pipeline,
            target_pipeline_2d,
            target_pipeline_2d_depth,
            sprite_pipeline,
            sprite_pipeline_depth,
            sprite_pipeline_noclip,
            sprite_pipeline_noclip_depth,
            target_sprite_pipeline,
            target_sprite_pipeline_depth,
            target_sprite_pipeline_noclip,
            target_sprite_pipeline_noclip_depth,
            globals_buffer,
            bind_group_layout,
            instance_buffers,
            instance_capacity,
            instance_ring: 0,
            sprite_buffers,
            sprite_capacity,
            sprite_ring: 0,
            pending: Vec::with_capacity(config.max_instances.min(4096)),
            sprite_pending: Vec::with_capacity(config.max_instances.min(4096)),
            batches: Vec::new(),
            material_layout,
            material_pipeline_layout,
            current_material: None,
            current_depth: false,
            current_clip: false,
            pending_resize: None,
            white,
            next_texture_id: 1,
            srgb,
            sample_count,
            msaa_view,
            surface_depth,
            custom_passes: Vec::new(),
            last_draw_calls: 0,
            last_batches: 0,
            last_instances: 0,
            adapter_info,
        })
    }

    pub(crate) fn srgb(&self) -> bool {
        self.srgb
    }

    pub(crate) fn draw_calls(&self) -> u32 {
        self.last_draw_calls
    }

    pub(crate) fn batch_count(&self) -> u32 {
        self.last_batches
    }

    pub(crate) fn instance_count(&self) -> u32 {
        self.last_instances
    }

    pub(crate) fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub(crate) fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    pub(crate) fn surface_format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    pub(crate) fn user_texture_format(&self) -> wgpu::TextureFormat {
        if self.srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        }
    }

    pub(crate) fn new_texture(
        &mut self,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        data: Option<&[u8]>,
        label: &str,
    ) -> Arc<GpuTexture> {
        let id = self.next_texture_id;
        self.next_texture_id += 1;
        Arc::new(create_gpu_texture(
            &self.device,
            &self.queue,
            &self.bind_group_layout,
            &self.globals_buffer,
            width.max(1),
            height.max(1),
            format,
            data,
            id,
            label,
            false,
        ))
    }

    pub(crate) fn wrap_texture(&mut self, texture: wgpu::Texture) -> Arc<GpuTexture> {
        let width = texture.width();
        let height = texture.height();
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let id = self.next_texture_id;
        self.next_texture_id += 1;
        let settings = (FilterMode::Linear, WrapMode::ClampToEdge);
        let sampler = create_sampler(&self.device, settings.0, settings.1);
        let bind_group = create_bind_group(
            &self.device,
            &self.bind_group_layout,
            &self.globals_buffer,
            &view,
            &sampler,
            "cici wrapped texture",
        );
        Arc::new(GpuTexture {
            width,
            height,
            id,
            bind_group: Mutex::new(bind_group),
            sampler: Mutex::new(sampler),
            view,
            settings: Mutex::new(settings),
            dirty: AtomicBool::new(false),
            depth_view: None,
            texture,
        })
    }

    pub(crate) fn push_render_pass<F>(&mut self, callback: F)
    where
        F: FnOnce(
                &wgpu::Device,
                &wgpu::Queue,
                &wgpu::TextureView,
                &mut wgpu::CommandEncoder,
            ) + 'static,
    {
        self.custom_passes.push(Box::new(callback));
    }

    fn refresh_texture(&self, texture: &GpuTexture) {        if !texture.dirty.swap(false, Ordering::AcqRel) {
            return;
        }
        let settings = *texture.settings.lock().unwrap();
        let sampler = create_sampler(&self.device, settings.0, settings.1);
        let bind_group = create_bind_group(
            &self.device,
            &self.bind_group_layout,
            &self.globals_buffer,
            &texture.view,
            &sampler,
            "cici texture",
        );
        *texture.sampler.lock().unwrap() = sampler;
        *texture.bind_group.lock().unwrap() = bind_group;
    }

    pub(crate) fn create_material(
        &self,
        fragment: &str,
        uniforms: &[u8],
    ) -> Result<Arc<MaterialInner>> {
        if uniforms.len() as u64 > MATERIAL_UNIFORM_BYTES {
            return Err(msg(format!(
                "material uniforms exceed {MATERIAL_UNIFORM_BYTES} bytes"
            )));
        }
        let source = format!("{SHADER_COMMON}\n{fragment}");
        let shader = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("cici material shader"),
                source: wgpu::ShaderSource::Wgsl(Cow::Owned(source)),
            });
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cici material uniforms"),
            size: MATERIAL_UNIFORM_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut padded = [0u8; MATERIAL_UNIFORM_BYTES as usize];
        padded[..uniforms.len()].copy_from_slice(uniforms);
        self.queue.write_buffer(&buffer, 0, &padded);
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cici material bind group"),
            layout: &self.material_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        let pipeline = create_pipeline(
            &self.device,
            &self.material_pipeline_layout,
            &shader,
            self.config.format,
            self.sample_count,
            DepthMode::Test,
        );
        let pipeline_2d = create_pipeline(
            &self.device,
            &self.material_pipeline_layout,
            &shader,
            self.config.format,
            self.sample_count,
            DepthMode::None,
        );
        let pipeline_2d_depth = create_pipeline(
            &self.device,
            &self.material_pipeline_layout,
            &shader,
            self.config.format,
            self.sample_count,
            DepthMode::Ignore,
        );
        let target_pipeline = create_pipeline(
            &self.device,
            &self.material_pipeline_layout,
            &shader,
            self.config.format,
            1,
            DepthMode::Test,
        );
        let target_pipeline_2d = create_pipeline(
            &self.device,
            &self.material_pipeline_layout,
            &shader,
            self.config.format,
            1,
            DepthMode::None,
        );
        let target_pipeline_2d_depth = create_pipeline(
            &self.device,
            &self.material_pipeline_layout,
            &shader,
            self.config.format,
            1,
            DepthMode::Ignore,
        );
        Ok(Arc::new(MaterialInner {
            pipeline,
            target_pipeline,
            pipeline_2d,
            target_pipeline_2d,
            pipeline_2d_depth,
            target_pipeline_2d_depth,
            bind_group,
            buffer,
            queue: self.queue.clone(),
        }))
    }

    pub(crate) fn new_render_target(&mut self, width: u32, height: u32) -> Arc<GpuTexture> {
        let id = self.next_texture_id;
        self.next_texture_id += 1;
        Arc::new(create_gpu_texture(
            &self.device,
            &self.queue,
            &self.bind_group_layout,
            &self.globals_buffer,
            width.max(1),
            height.max(1),
            self.config.format,
            None,
            id,
            "cici render target",
            true,
        ))
    }

    pub(crate) fn read_texture(&self, texture: &GpuTexture) -> Result<crate::image::Image> {
        let width = texture.width;
        let height = texture.height;
        let unpadded = width * 4;
        let padded = ((unpadded + 255) / 256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cici readback"),
            size: (padded as u64) * (height as u64),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cici readback encoder"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &texture.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));

        let slice = buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|err| msg(format!("readback poll failed: {err}")))?;
        rx.recv()
            .map_err(|err| msg(format!("readback failed: {err}")))?
            .map_err(|err| msg(format!("readback map failed: {err}")))?;

        let data = slice
            .get_mapped_range()
            .map_err(|err| msg(format!("readback map failed: {err}")))?;
        let mut pixels = Vec::with_capacity((unpadded * height) as usize);
        for row in 0..height {
            let start = (row * padded) as usize;
            pixels.extend_from_slice(&data[start..start + unpadded as usize]);
        }
        drop(data);
        buffer.unmap();

        crate::image::Image::from_rgba8(width, height, pixels)
    }

    pub(crate) fn render_to_texture(
        &mut self,
        target: &GpuTexture,
        clear: Color,
        globals: Globals,
    ) -> Result<()> {
        let pending = std::mem::take(&mut self.pending);
        let sprite_pending = std::mem::take(&mut self.sprite_pending);
        let batches = std::mem::take(&mut self.batches);
        let instance_ring = self.instance_ring;
        let sprite_ring = self.sprite_ring;
        self.last_instances = (pending.len() + sprite_pending.len()) as u32;
        self.last_batches = batches.len() as u32;
        self.last_draw_calls = batches.len() as u32;

        if !pending.is_empty() {
            if pending.len() > self.instance_capacity {
                let capacity = pending.len().next_power_of_two();
                self.instance_buffers = [
                    make_instance_buffer(&self.device, capacity),
                    make_instance_buffer(&self.device, capacity),
                ];
                self.instance_capacity = capacity;
            }
            self.queue
                .write_buffer(&self.instance_buffers[instance_ring], 0, bytemuck::cast_slice(&pending));
        }
        if !sprite_pending.is_empty() {
            if sprite_pending.len() > self.sprite_capacity {
                let capacity = sprite_pending.len().next_power_of_two();
                self.sprite_buffers = [
                    make_sprite_buffer(&self.device, capacity),
                    make_sprite_buffer(&self.device, capacity),
                ];
                self.sprite_capacity = capacity;
            }
            self.queue
                .write_buffer(&self.sprite_buffers[sprite_ring], 0, bytemuck::cast_slice(&sprite_pending));
        }
        self.queue
            .write_buffer(&self.globals_buffer, 0, bytemuck::bytes_of(&globals));

        for batch in &batches {
            self.refresh_texture(&batch.texture);
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cici target encoder"),
            });
        {
            let color_attachment = Some(wgpu::RenderPassColorAttachment {
                view: &target.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: clear.r as f64,
                        g: clear.g as f64,
                        b: clear.b as f64,
                        a: clear.a as f64,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            });
            let use_depth = batches.iter().any(|batch| batch.depth);
            let depth_attachment = if use_depth {
                target
                    .depth_view
                    .as_ref()
                    .map(|view| wgpu::RenderPassDepthStencilAttachment {
                        view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    })
            } else {
                None
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cici target pass"),
                color_attachments: &[color_attachment],
                depth_stencil_attachment: depth_attachment,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            for batch in &batches {
                pass.set_bind_group(0, &*batch.texture.bind_group.lock().unwrap(), &[]);
                if batch.kind == BatchKind::Sprite {
                    if batch.clip {
                        if use_depth {
                            pass.set_pipeline(&self.target_sprite_pipeline_depth);
                        } else {
                            pass.set_pipeline(&self.target_sprite_pipeline);
                        }
                    } else if use_depth {
                        pass.set_pipeline(&self.target_sprite_pipeline_noclip_depth);
                    } else {
                        pass.set_pipeline(&self.target_sprite_pipeline_noclip);
                    }
                    let start = batch.start as u64 * SPRITE_BYTES;
                    let end = start + batch.count as u64 * SPRITE_BYTES;
                    pass.set_vertex_buffer(0, self.sprite_buffers[sprite_ring].slice(start..end));
                } else {
                    match &batch.material {
                        Some(material) => {
                            if batch.depth {
                                pass.set_pipeline(&material.target_pipeline);
                            } else if use_depth {
                                pass.set_pipeline(&material.target_pipeline_2d_depth);
                            } else {
                                pass.set_pipeline(&material.target_pipeline_2d);
                            }
                            pass.set_bind_group(1, &material.bind_group, &[]);
                        }
                        None => {
                            if batch.depth {
                                pass.set_pipeline(&self.target_pipeline);
                            } else if use_depth {
                                pass.set_pipeline(&self.target_pipeline_2d_depth);
                            } else {
                                pass.set_pipeline(&self.target_pipeline_2d);
                            }
                        }
                    }
                    let start = batch.start as u64 * INSTANCE_BYTES;
                    let end = start + batch.count as u64 * INSTANCE_BYTES;
                    pass.set_vertex_buffer(0, self.instance_buffers[instance_ring].slice(start..end));
                }
                pass.draw(0..6, 0..batch.count);
            }
        }
        for callback in self.custom_passes.drain(..) {
            callback(&self.device, &self.queue, &target.view, &mut encoder);
        }
        self.queue.submit(std::iter::once(encoder.finish()));
        self.instance_ring ^= 1;
        self.sprite_ring ^= 1;
        self.recycle(pending, sprite_pending, batches);
        Ok(())
    }

    pub(crate) fn upload_rgba(
        &self,
        texture: &GpuTexture,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        data: &[u8],
    ) {
        texture.upload(&self.queue, x, y, w, h, data);
    }

    pub(crate) fn set_material(&mut self, material: Option<Arc<MaterialInner>>) {
        self.current_material = material;
    }

    pub(crate) fn set_depth_mode(&mut self, depth: bool) {
        self.current_depth = depth;
    }

    pub(crate) fn depth_mode(&self) -> bool {
        self.current_depth
    }

    pub(crate) fn set_clip_enabled(&mut self, clip: bool) {
        self.current_clip = clip;
    }

    fn recycle(
        &mut self,
        mut pending: Vec<Instance>,
        mut sprite_pending: Vec<SpriteInstance>,
        mut batches: Vec<Batch>,
    ) {
        pending.clear();
        sprite_pending.clear();
        batches.clear();
        self.pending = pending;
        self.sprite_pending = sprite_pending;
        self.batches = batches;
    }

    pub(crate) fn has_work(&self) -> bool {
        !self.pending.is_empty() || !self.sprite_pending.is_empty() || !self.custom_passes.is_empty()
    }

    pub(crate) fn push(&mut self, texture: &Arc<GpuTexture>, instance: Instance) {
        let start = self.pending.len() as u32;
        let same = match self.batches.last() {
            Some(batch) => {
                Arc::ptr_eq(&batch.texture, texture)
                    && batch.depth == self.current_depth
                    && batch.start + batch.count == start
                    && match (&batch.material, &self.current_material) {
                        (None, None) => true,
                        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                        _ => false,
                    }
            }
            None => false,
        };
        if same {
            if let Some(batch) = self.batches.last_mut() {
                batch.count += 1;
            }
        } else {
            self.batches.push(Batch {
                kind: BatchKind::Full,
                clip: false,
                texture: texture.clone(),
                material: self.current_material.clone(),
                depth: self.current_depth,
                start,
                count: 1,
            });
        }
        self.pending.push(instance);
    }

    pub(crate) fn push_sprite(&mut self, texture: &Arc<GpuTexture>, instance: SpriteInstance) {
        self.push_sprite_inner(texture, instance);
    }

    pub(crate) fn push_solid_sprite(&mut self, instance: SpriteInstance) {
        let white = self.white.clone();
        self.push_sprite_inner(&white, instance);
    }

    fn push_sprite_inner(&mut self, texture: &Arc<GpuTexture>, instance: SpriteInstance) {
        let start = self.sprite_pending.len() as u32;
        let same = match self.batches.last() {
            Some(batch) => {
                batch.kind == BatchKind::Sprite
                    && batch.clip == self.current_clip
                    && Arc::ptr_eq(&batch.texture, texture)
                    && batch.start + batch.count == start
            }
            None => false,
        };
        if same {
            if let Some(batch) = self.batches.last_mut() {
                batch.count += 1;
            }
        } else {
            self.batches.push(Batch {
                kind: BatchKind::Sprite,
                clip: self.current_clip,
                texture: texture.clone(),
                material: None,
                depth: false,
                start,
                count: 1,
            });
        }
        self.sprite_pending.push(instance);
    }

    pub(crate) fn push_solid(&mut self, instance: Instance) {
        let start = self.pending.len() as u32;
        let same = match self.batches.last() {
            Some(batch) => {
                Arc::ptr_eq(&batch.texture, &self.white)
                    && batch.depth == self.current_depth
                    && batch.start + batch.count == start
                    && match (&batch.material, &self.current_material) {
                        (None, None) => true,
                        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                        _ => false,
                    }
            }
            None => false,
        };
        if same {
            if let Some(batch) = self.batches.last_mut() {
                batch.count += 1;
            }
        } else {
            self.batches.push(Batch {
                kind: BatchKind::Full,
                clip: false,
                texture: self.white.clone(),
                material: self.current_material.clone(),
                depth: self.current_depth,
                start,
                count: 1,
            });
        }
        self.pending.push(instance);
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        if self.config.width == width && self.config.height == height {
            self.pending_resize = None;
            return;
        }
        self.pending_resize = Some((width, height));
    }

    fn apply_pending_resize(&mut self) {
        let Some((width, height)) = self.pending_resize.take() else {
            return;
        };
        if width == 0 || height == 0 {
            return;
        }
        if self.config.width == width && self.config.height == height {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        if self.sample_count > 1 {
            self.msaa_view = Some(create_msaa_view(
                &self.device,
                width,
                height,
                self.config.format,
                self.sample_count,
            ));
        }
        self.surface_depth =
            create_depth_view(&self.device, width, height, self.sample_count);
    }

    fn reconfigure(&mut self) {
        if self.config.width > 0 && self.config.height > 0 {
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub(crate) fn present(&mut self, clear: Color, globals: Globals) -> Result<()> {
        self.apply_pending_resize();

        let pending = std::mem::take(&mut self.pending);
        let sprite_pending = std::mem::take(&mut self.sprite_pending);
        let batches = std::mem::take(&mut self.batches);
        let instance_ring = self.instance_ring;
        let sprite_ring = self.sprite_ring;
        self.last_instances = (pending.len() + sprite_pending.len()) as u32;
        self.last_batches = batches.len() as u32;
        self.last_draw_calls = batches.len() as u32;

        if !pending.is_empty() {
            if pending.len() > self.instance_capacity {
                let capacity = pending.len().next_power_of_two();
                self.instance_buffers = [
                    make_instance_buffer(&self.device, capacity),
                    make_instance_buffer(&self.device, capacity),
                ];
                self.instance_capacity = capacity;
            }
            self.queue
                .write_buffer(&self.instance_buffers[instance_ring], 0, bytemuck::cast_slice(&pending));
        }
        if !sprite_pending.is_empty() {
            if sprite_pending.len() > self.sprite_capacity {
                let capacity = sprite_pending.len().next_power_of_two();
                self.sprite_buffers = [
                    make_sprite_buffer(&self.device, capacity),
                    make_sprite_buffer(&self.device, capacity),
                ];
                self.sprite_capacity = capacity;
            }
            self.queue
                .write_buffer(&self.sprite_buffers[sprite_ring], 0, bytemuck::cast_slice(&sprite_pending));
        }

        self.queue
            .write_buffer(&self.globals_buffer, 0, bytemuck::bytes_of(&globals));

        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.reconfigure();
                self.recycle(pending, sprite_pending, batches);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                self.reconfigure();
                self.recycle(pending, sprite_pending, batches);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {
                self.recycle(pending, sprite_pending, batches);
                return Ok(());
            }
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let target_view = match &self.msaa_view {
            Some(msaa) => msaa,
            None => &view,
        };
        let resolve_target = if self.msaa_view.is_some() {
            Some(&view)
        } else {
            None
        };

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cici encoder"),
            });

        for batch in &batches {
            self.refresh_texture(&batch.texture);
        }

        {
            let color_attachment = Some(wgpu::RenderPassColorAttachment {
                view: target_view,
                depth_slice: None,
                resolve_target,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: clear.r as f64,
                        g: clear.g as f64,
                        b: clear.b as f64,
                        a: clear.a as f64,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            });

            let use_depth = batches.iter().any(|batch| batch.depth);
            let depth_attachment = if use_depth {
                Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.surface_depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                })
            } else {
                None
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cici pass"),
                color_attachments: &[color_attachment],
                depth_stencil_attachment: depth_attachment,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            for batch in &batches {
                pass.set_bind_group(0, &*batch.texture.bind_group.lock().unwrap(), &[]);
                if batch.kind == BatchKind::Sprite {
                    if batch.clip {
                        if use_depth {
                            pass.set_pipeline(&self.sprite_pipeline_depth);
                        } else {
                            pass.set_pipeline(&self.sprite_pipeline);
                        }
                    } else if use_depth {
                        pass.set_pipeline(&self.sprite_pipeline_noclip_depth);
                    } else {
                        pass.set_pipeline(&self.sprite_pipeline_noclip);
                    }
                    let start = batch.start as u64 * SPRITE_BYTES;
                    let end = start + batch.count as u64 * SPRITE_BYTES;
                    pass.set_vertex_buffer(0, self.sprite_buffers[sprite_ring].slice(start..end));
                } else {
                    match &batch.material {
                        Some(material) => {
                            if batch.depth {
                                pass.set_pipeline(&material.pipeline);
                            } else if use_depth {
                                pass.set_pipeline(&material.pipeline_2d_depth);
                            } else {
                                pass.set_pipeline(&material.pipeline_2d);
                            }
                            pass.set_bind_group(1, &material.bind_group, &[]);
                        }
                        None => {
                            if batch.depth {
                                pass.set_pipeline(&self.pipeline);
                            } else if use_depth {
                                pass.set_pipeline(&self.pipeline_2d_depth);
                            } else {
                                pass.set_pipeline(&self.pipeline_2d);
                            }
                        }
                    }
                    let start = batch.start as u64 * INSTANCE_BYTES;
                    let end = start + batch.count as u64 * INSTANCE_BYTES;
                    pass.set_vertex_buffer(0, self.instance_buffers[instance_ring].slice(start..end));
                }
                pass.draw(0..6, 0..batch.count);
            }
        }

        for callback in self.custom_passes.drain(..) {
            callback(&self.device, &self.queue, &view, &mut encoder);
        }
        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(frame);
        self.instance_ring ^= 1;
        self.sprite_ring ^= 1;
        self.recycle(pending, sprite_pending, batches);
        Ok(())
    }
}

fn depth_state(mode: DepthMode) -> Option<wgpu::DepthStencilState> {
    match mode {
        DepthMode::None => None,
        DepthMode::Ignore => Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        DepthMode::Test => Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
    }
}

fn create_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    format: wgpu::TextureFormat,
    sample_count: u32,
    depth: DepthMode,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("cici pipeline"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: INSTANCE_BYTES,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &ATTRIBUTES,
            })],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: depth_state(depth),
        multisample: wgpu::MultisampleState {
            count: sample_count,
            ..Default::default()
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn create_sprite_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    format: wgpu::TextureFormat,
    sample_count: u32,
    depth: DepthMode,
    entry: &str,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("cici sprite pipeline"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: SPRITE_BYTES,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &SPRITE_ATTRS,
            })],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: depth_state(depth),
        multisample: wgpu::MultisampleState {
            count: sample_count,
            ..Default::default()
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

const SPRITE_ATTRS: [wgpu::VertexAttribute; 7] = wgpu::vertex_attr_array![
    0 => Float32x2,
    1 => Float32x2,
    2 => Float32x2,
    3 => Float32x2,
    4 => Float32x4,
    5 => Float32,
    6 => Float32x4,
];

const ATTRIBUTES: [wgpu::VertexAttribute; 14] = wgpu::vertex_attr_array![
    0 => Float32x2,
    1 => Float32x2,
    2 => Float32x2,
    3 => Float32x2,
    4 => Float32x4,
    5 => Float32,
    6 => Float32,
    7 => Float32,
    8 => Float32,
    9 => Float32x4,
    10 => Float32,
    11 => Float32x2,
    12 => Float32x2,
    13 => Float32x2,
];

#[cfg(not(target_family = "wasm"))]
fn backend_from_env() -> Option<Backend> {
    let value = std::env::var("CICI_BACKEND").ok()?;
    match value.to_ascii_lowercase().as_str() {
        "vulkan" | "vk" => Some(Backend::Vulkan),
        "opengl" | "gl" | "gles" => Some(Backend::OpenGl),
        "metal" => Some(Backend::Metal),
        "dx12" | "d3d12" => Some(Backend::Dx12),
        "auto" => Some(Backend::Auto),
        _ => None,
    }
}

#[cfg(target_family = "wasm")]
fn backend_from_env() -> Option<Backend> {
    None
}

fn choose_format(caps: &wgpu::SurfaceCapabilities) -> wgpu::TextureFormat {
    caps.formats
        .iter()
        .copied()
        .find(|format| !format.is_srgb())
        .unwrap_or(caps.formats[0])
}

fn create_depth_view(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    sample_count: u32,
) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("cici depth"),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

fn create_msaa_view(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
    sample_count: u32,
) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("cici msaa target"),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

fn make_instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("cici instances"),
        size: capacity.max(1) as u64 * INSTANCE_BYTES,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn make_sprite_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("cici sprites"),
        size: capacity.max(1) as u64 * SPRITE_BYTES,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

#[allow(clippy::too_many_arguments)]
fn create_gpu_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    globals: &wgpu::Buffer,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
    data: Option<&[u8]>,
    id: u64,
    label: &str,
    with_depth: bool,
) -> GpuTexture {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });

    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

    let settings = (FilterMode::Linear, WrapMode::ClampToEdge);
    let sampler = create_sampler(device, settings.0, settings.1);
    let bind_group = create_bind_group(device, layout, globals, &view, &sampler, label);

    if let Some(data) = data {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }

    let depth_view = if with_depth {
        Some(create_depth_view(device, width, height, 1))
    } else {
        None
    };

    GpuTexture {
        width,
        height,
        id,
        bind_group: Mutex::new(bind_group),
        sampler: Mutex::new(sampler),
        view,
        settings: Mutex::new(settings),
        dirty: AtomicBool::new(false),
        depth_view,
        texture,
    }
}

fn create_sampler(
    device: &wgpu::Device,
    filter: FilterMode,
    wrap: WrapMode,
) -> wgpu::Sampler {
    let filter = match filter {
        FilterMode::Linear => wgpu::FilterMode::Linear,
        FilterMode::Nearest => wgpu::FilterMode::Nearest,
    };
    let address = match wrap {
        WrapMode::ClampToEdge => wgpu::AddressMode::ClampToEdge,
        WrapMode::Repeat => wgpu::AddressMode::Repeat,
        WrapMode::MirrorRepeat => wgpu::AddressMode::MirrorRepeat,
    };
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("cici sampler"),
        address_mode_u: address,
        address_mode_v: address,
        address_mode_w: address,
        mag_filter: filter,
        min_filter: filter,
        ..Default::default()
    })
}

fn create_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    globals: &wgpu::Buffer,
    view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
    label: &str,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}
