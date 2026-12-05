use std::borrow::Cow;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};

use crate::color::Color;
use crate::config::{Backend, Config};
use crate::{msg, Result};

const SHADER: &str = include_str!("shader.wgsl");
const INSTANCE_BYTES: u64 = 64;

pub(crate) const KIND_TEXTURE: f32 = 0.0;
pub(crate) const KIND_ROUND_RECT: f32 = 1.0;
pub(crate) const KIND_CIRCLE: f32 = 2.0;
pub(crate) const KIND_TRIANGLE: f32 = 3.0;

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
}

pub(crate) struct GpuTexture {
    pub width: u32,
    pub height: u32,
    pub id: u64,
    pub bind_group: wgpu::BindGroup,
    texture: wgpu::Texture,
}

impl GpuTexture {
    pub(crate) fn wgpu_texture(&self) -> &wgpu::Texture {
        &self.texture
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
    texture: Arc<GpuTexture>,
    start: u32,
    count: u32,
}

pub(crate) struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    globals_buffer: wgpu::Buffer,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    instance_buffer: wgpu::Buffer,
    instance_capacity: usize,
    pending: Vec<Instance>,
    batches: Vec<Batch>,
    pending_resize: Option<(u32, u32)>,
    white: Arc<GpuTexture>,
    next_texture_id: u64,
    srgb: bool,
    sample_count: u32,
    msaa_view: Option<wgpu::TextureView>,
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

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("cici sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cici globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cici shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER)),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cici pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let attributes = ATTRIBUTES;
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cici pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: INSTANCE_BYTES,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attributes,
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
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: sample_count,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let instance_capacity = config.max_instances.max(1024);
        let instance_buffer = make_instance_buffer(&device, instance_capacity);

        let white = Arc::new(create_gpu_texture(
            &device,
            &queue,
            &bind_group_layout,
            &sampler,
            &globals_buffer,
            1,
            1,
            wgpu::TextureFormat::Rgba8Unorm,
            Some(&[255u8, 255, 255, 255]),
            0,
            "cici white",
        ));

        Ok(Self {
            device,
            queue,
            surface,
            config: surface_config,
            pipeline,
            globals_buffer,
            bind_group_layout,
            sampler,
            instance_buffer,
            instance_capacity,
            pending: Vec::with_capacity(config.max_instances.min(4096)),
            batches: Vec::new(),
            pending_resize: None,
            white,
            next_texture_id: 1,
            srgb,
            sample_count,
            msaa_view,
            adapter_info,
        })
    }

    pub(crate) fn srgb(&self) -> bool {
        self.srgb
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
            &self.sampler,
            &self.globals_buffer,
            width.max(1),
            height.max(1),
            format,
            data,
            id,
            label,
        ))
    }

    pub(crate) fn wrap_texture(&mut self, texture: wgpu::Texture) -> Arc<GpuTexture> {
        let width = texture.width();
        let height = texture.height();
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let id = self.next_texture_id;
        self.next_texture_id += 1;
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cici wrapped texture"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.globals_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        Arc::new(GpuTexture {
            width,
            height,
            id,
            bind_group,
            texture,
        })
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

    pub(crate) fn push(&mut self, texture: &Arc<GpuTexture>, instance: Instance) {
        let start = self.pending.len() as u32;
        let same = match self.batches.last() {
            Some(batch) => {
                Arc::ptr_eq(&batch.texture, texture) && batch.start + batch.count == start
            }
            None => false,
        };
        if same {
            if let Some(batch) = self.batches.last_mut() {
                batch.count += 1;
            }
        } else {
            self.batches.push(Batch {
                texture: texture.clone(),
                start,
                count: 1,
            });
        }
        self.pending.push(instance);
    }

    pub(crate) fn push_solid(&mut self, instance: Instance) {
        let start = self.pending.len() as u32;
        let same = match self.batches.last() {
            Some(batch) => {
                Arc::ptr_eq(&batch.texture, &self.white) && batch.start + batch.count == start
            }
            None => false,
        };
        if same {
            if let Some(batch) = self.batches.last_mut() {
                batch.count += 1;
            }
        } else {
            self.batches.push(Batch {
                texture: self.white.clone(),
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
    }

    fn reconfigure(&mut self) {
        if self.config.width > 0 && self.config.height > 0 {
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub(crate) fn present(&mut self, clear: Color, globals: Globals) -> Result<()> {
        self.apply_pending_resize();

        let pending = std::mem::take(&mut self.pending);
        let batches = std::mem::take(&mut self.batches);

        if !pending.is_empty() {
            if pending.len() > self.instance_capacity {
                let capacity = pending.len().next_power_of_two();
                self.instance_buffer = make_instance_buffer(&self.device, capacity);
                self.instance_capacity = capacity;
            }
            self.queue
                .write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(&pending));
        }

        self.queue
            .write_buffer(&self.globals_buffer, 0, bytemuck::bytes_of(&globals));

        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.reconfigure();
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                self.reconfigure();
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => return Ok(()),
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

            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cici pass"),
                color_attachments: &[color_attachment],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            pass.set_pipeline(&self.pipeline);

            for batch in &batches {
                pass.set_bind_group(0, &batch.texture.bind_group, &[]);
                let start = batch.start as u64 * INSTANCE_BYTES;
                let end = start + batch.count as u64 * INSTANCE_BYTES;
                pass.set_vertex_buffer(0, self.instance_buffer.slice(start..end));
                pass.draw(0..6, 0..batch.count);
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(frame);
        Ok(())
    }
}

const ATTRIBUTES: [wgpu::VertexAttribute; 9] = wgpu::vertex_attr_array![
    0 => Float32x2,
    1 => Float32x2,
    2 => Float32x2,
    3 => Float32x2,
    4 => Float32x4,
    5 => Float32,
    6 => Float32,
    7 => Float32,
    8 => Float32,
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

fn make_instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("cici instances"),
        size: capacity.max(1) as u64 * INSTANCE_BYTES,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

#[allow(clippy::too_many_arguments)]
fn create_gpu_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    globals: &wgpu::Buffer,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
    data: Option<&[u8]>,
    id: u64,
    label: &str,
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
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    });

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

    GpuTexture {
        width,
        height,
        id,
        bind_group,
        texture,
    }
}
