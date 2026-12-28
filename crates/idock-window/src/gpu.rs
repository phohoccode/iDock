use crate::layout::{PhoneFrameLayout, PhoneOrientation};
use crate::scheduler::PresentModePolicy;
use bytemuck::{Pod, Zeroable};
use idock_core::{ColorRange, IdockError, PixelFormat, Result, VideoFrame};
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

/// Realistic Floating iPhone Pro Chassis + BT.709 Full-Range NV12 / RGBA8 WGSL Shader.
/// Renders:
/// - Transparent outer corners (premultiplied alpha)
/// - Soft ambient drop shadow
/// - Metallic Space-Black Titanium outer rail with subtle specular rim shading
/// - Protruding interactive side buttons (Action, Volume Up, Volume Down, Power/Lock)
/// - Deep OLED black bezel + anti-aliased rounded screen cutout
/// - Subtle top-right close badge on hover
pub(crate) const SHADER_WGSL: &str = include_str!("shaders/chassis.wgsl");

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Uniforms {
    aspect: f32,
    is_nv12: f32,
    surface_is_srgb: f32,
    hover_close: f32,
    body_rect: [f32; 4],
    screen_rect: [f32; 4],
    flags: [f32; 4],
    extra: [f32; 4],
}

struct HudOverlayState {
    ctx: egui::Context,
    renderer: egui_wgpu::Renderer,
    cached_lines: Vec<String>,
    cached_size: (u32, u32),
    cached_ppp_bits: u32,
    cached_orientation: PhoneOrientation,
    cached_tris: Vec<egui::ClippedPrimitive>,
    cached_screen_desc: egui_wgpu::ScreenDescriptor,
}

pub struct GpuRenderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform_buf: wgpu::Buffer,
    rgba_texture: wgpu::Texture,
    y_texture: wgpu::Texture,
    uv_texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    tex_size: (u32, u32),
    allocated_format: PixelFormat,
    active_format: PixelFormat,
    active_color_range: ColorRange,
    premultiplied: bool,
    adapter_name: String,
    hud_overlay: Option<HudOverlayState>,
}

impl GpuRenderer {
    pub async fn new(window: Arc<Window>, present_policy: PresentModePolicy) -> Result<Self> {
        let size = window.inner_size();

        // On Windows, prefer Vulkan first so winit's `with_transparent(true)` (DWM alpha)
        // composites truly transparent corners & soft drop shadow; fall back to DX12 if needed.
        #[cfg(target_os = "windows")]
        let backend_attempts: &[wgpu::Backends] = &[wgpu::Backends::VULKAN, wgpu::Backends::DX12];
        #[cfg(not(target_os = "windows"))]
        let backend_attempts: &[wgpu::Backends] = &[wgpu::Backends::all()];

        let mut selected = None;
        let mut last_gpu_err: Option<String> = None;
        for &backends in backend_attempts {
            let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                backends,
                flags: wgpu::InstanceFlags::empty(),
                ..Default::default()
            });
            let Ok(surface) = instance.create_surface(Arc::clone(&window)) else {
                last_gpu_err = Some(format!("create_surface failed on {backends:?}"));
                continue;
            };
            let power_preference = if std::env::var("IDOCK_GPU_PREFERENCE")
                .map(|v| v.trim().eq_ignore_ascii_case("dgpu"))
                .unwrap_or(false)
            {
                wgpu::PowerPreference::HighPerformance
            } else {
                wgpu::PowerPreference::LowPower
            };
            let Some(adapter) = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference,
                    compatible_surface: Some(&surface),
                    force_fallback_adapter: false,
                })
                .await
            else {
                last_gpu_err = Some(format!("no compatible adapter on {backends:?}"));
                continue;
            };
            let caps = surface.get_capabilities(&adapter);
            if caps.formats.is_empty() || caps.alpha_modes.is_empty() {
                last_gpu_err = Some(format!("empty surface capabilities on {backends:?}"));
                continue;
            }
            match adapter
                .request_device(&wgpu::DeviceDescriptor::default(), None)
                .await
            {
                Ok((device, queue)) => {
                    selected = Some((surface, adapter, device, queue, caps));
                    break;
                }
                Err(e) => {
                    tracing::warn!(
                        "GPU request_device failed on {backends:?}: {e}; trying next backend"
                    );
                    last_gpu_err = Some(format!("request_device on {backends:?}: {e}"));
                }
            }
        }
        let (surface, adapter, device, queue, caps) = selected.ok_or_else(|| {
            IdockError::Window(format!(
                "No suitable GPU adapter/device available ({})",
                last_gpu_err.unwrap_or_else(|| "all backends failed".into())
            ))
        })?;
        let info = adapter.get_info();
        let adapter_name = format!("{} ({:?})", info.name, info.backend);
        tracing::info!("GPU adapter: {}", adapter_name);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let present_mode = present_policy.select_present_mode(&caps.present_modes);

        let alpha_mode = if caps
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::PreMultiplied)
        {
            wgpu::CompositeAlphaMode::PreMultiplied
        } else if caps
            .alpha_modes
            .contains(&wgpu::CompositeAlphaMode::PostMultiplied)
        {
            wgpu::CompositeAlphaMode::PostMultiplied
        } else {
            caps.alpha_modes[0]
        };
        tracing::info!(
            "GPU surface present_modes: {:?} -> selected {:?} (alpha={:?}, DWM transparent compositing)",
            caps.present_modes,
            present_mode,
            alpha_mode
        );
        // On Windows with winit `with_transparent(true)`, DWM always composites premultiplied alpha
        // even when Vulkan reports `Opaque` in `VK_KHR_win32_surface`.
        let premultiplied =
            cfg!(target_os = "windows") || alpha_mode == wgpu::CompositeAlphaMode::PreMultiplied;

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: present_policy.desired_maximum_frame_latency(),
        };
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("idock_iphone_chassis_shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_WGSL.into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("idock_bind_group_layout"),
            entries: &[
                tex_entry(0),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                tex_entry(3),
                tex_entry(4),
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("idock_pipeline_layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("idock_video_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("idock_linear_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let l = PhoneFrameLayout::new();
        let uniforms = Uniforms {
            aspect: config.width as f32 / config.height.max(1) as f32,
            is_nv12: 0.0,
            surface_is_srgb: if config.format.is_srgb() { 1.0 } else { 0.0 },
            hover_close: 0.0,
            body_rect: [l.body_x0, l.body_y0, l.body_x1, l.body_y1],
            screen_rect: [l.screen_x0, l.screen_y0, l.screen_x1, l.screen_y1],
            flags: [if premultiplied { 1.0 } else { 0.0 }, 1.0, 0.0, 0.0],
            extra: [0.0, 0.0, 0.0, 0.0],
        };
        let uniform_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("idock_uniforms"),
            contents: bytemuck::bytes_of(&uniforms),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let (rgba_texture, y_texture, uv_texture, bind_group) = create_frame_textures(
            &device,
            &bind_group_layout,
            &sampler,
            &uniform_buf,
            2,
            2,
            PixelFormat::Rgba8,
        );

        Ok(Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            bind_group_layout,
            sampler,
            uniform_buf,
            rgba_texture,
            y_texture,
            uv_texture,
            bind_group,
            tex_size: (2, 2),
            allocated_format: PixelFormat::Rgba8,
            active_format: PixelFormat::Rgba8,
            active_color_range: ColorRange::Full,
            premultiplied,
            adapter_name,
            hud_overlay: None,
        })
    }

    pub fn active_color_range(&self) -> ColorRange {
        self.active_color_range
    }

    pub fn adapter_name(&self) -> &str {
        &self.adapter_name
    }

    pub fn present_mode(&self) -> wgpu::PresentMode {
        self.config.present_mode
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    pub fn upload_frame(&mut self, frame: &VideoFrame) {
        if frame.width < 2 || frame.height < 2 {
            return;
        }
        if self.tex_size != (frame.width, frame.height) || self.allocated_format != frame.format {
            let (rgba, y, uv, bg) = create_frame_textures(
                &self.device,
                &self.bind_group_layout,
                &self.sampler,
                &self.uniform_buf,
                frame.width,
                frame.height,
                frame.format,
            );
            self.rgba_texture = rgba;
            self.y_texture = y;
            self.uv_texture = uv;
            self.bind_group = bg;
            self.tex_size = (frame.width, frame.height);
            self.allocated_format = frame.format;
        }

        self.active_format = frame.format;
        self.active_color_range = frame.meta.color_range;

        match frame.format {
            PixelFormat::Rgba8 => {
                let expected_len = (frame.width * frame.height * 4) as usize;
                if frame.data.len() < expected_len {
                    return;
                }
                self.queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &self.rgba_texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    &frame.data[..expected_len],
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(4 * frame.width),
                        rows_per_image: Some(frame.height),
                    },
                    wgpu::Extent3d {
                        width: frame.width,
                        height: frame.height,
                        depth_or_array_layers: 1,
                    },
                );
            }
            PixelFormat::Nv12 => {
                // Preserve GPU-aligned row stride (e.g. 256-byte aligned D3D11 staging pitch)
                // directly into `wgpu::Queue::write_texture` so `wgpu` takes its zero-repack fast path.
                let row_stride = frame.nv12_row_stride();
                let y_len = (row_stride * frame.height) as usize;
                let uv_w = (frame.width / 2).max(1);
                let uv_h = (frame.height / 2).max(1);
                let uv_len = (row_stride * uv_h) as usize;
                if frame.data.len() < y_len + uv_len {
                    return;
                }
                self.queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &self.y_texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    &frame.data[..y_len],
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(row_stride),
                        rows_per_image: Some(frame.height),
                    },
                    wgpu::Extent3d {
                        width: frame.width,
                        height: frame.height,
                        depth_or_array_layers: 1,
                    },
                );
                self.queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &self.uv_texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    &frame.data[y_len..y_len + uv_len],
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(row_stride),
                        rows_per_image: Some(uv_h),
                    },
                    wgpu::Extent3d {
                        width: uv_w,
                        height: uv_h,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        layout: PhoneFrameLayout,
        orientation: PhoneOrientation,
        hover_close: f32,
        hover_button: f32,
        pressed_button: f32,
        pending_frame_id: Option<idock_core::MediaId>,
        has_uploaded_frame: bool,
        hud_lines: Option<&[String]>,
        scale_factor: f32,
        is_android: bool,
    ) -> Result<idock_core::RenderOutcome> {
        let video_is_landscape = if self.tex_size.0 > self.tex_size.1 {
            1.0
        } else {
            0.0
        };
        let uniforms = Uniforms {
            aspect: self.config.width as f32 / self.config.height.max(1) as f32,
            is_nv12: if self.active_format == PixelFormat::Nv12 {
                1.0
            } else {
                0.0
            },
            surface_is_srgb: if self.config.format.is_srgb() {
                1.0
            } else {
                0.0
            },
            hover_close,
            body_rect: [
                layout.body_x0,
                layout.body_y0,
                layout.body_x1,
                layout.body_y1,
            ],
            screen_rect: [
                layout.screen_x0,
                layout.screen_y0,
                layout.screen_x1,
                layout.screen_y1,
            ],
            flags: [
                if self.premultiplied { 1.0 } else { 0.0 },
                1.0,
                hover_button,
                pressed_button,
            ],
            extra: [
                orientation.as_shader_f32(),
                video_is_landscape,
                if self.active_color_range == ColorRange::Limited {
                    1.0
                } else {
                    0.0
                },
                if is_android { 1.0 } else { 0.0 },
            ],
        };
        self.queue
            .write_buffer(&self.uniform_buf, 0, bytemuck::bytes_of(&uniforms));

        let output = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return Ok(idock_core::RenderOutcome::SurfaceReconfigured);
            }
            Err(e) => return Err(IdockError::Window(format!("surface error: {e}"))),
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("idock_render_encoder"),
            });

        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("idock_render_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rpass.set_pipeline(&self.pipeline);
            rpass.set_bind_group(0, &self.bind_group, &[]);
            rpass.draw(0..6, 0..1);
        }

        // Optional translucent on-screen FPS/Bitrate/Latency HUD (lazy-initialized; cached at 2Hz
        // so 58/60 frames per second skip egui layout, tessellation, and vertex buffer uploads!)
        let mut freed_hud_textures: Vec<egui::TextureId> = Vec::new();
        if let Some(lines) = hud_lines.filter(|l| !l.is_empty()) {
            let ppp = scale_factor.clamp(1.0, 4.0);
            let ppp_bits = ppp.to_bits();
            let cur_size = (self.config.width, self.config.height);
            let hud = self.hud_overlay.get_or_insert_with(|| HudOverlayState {
                ctx: egui::Context::default(),
                renderer: egui_wgpu::Renderer::new(
                    &self.device,
                    self.config.format,
                    None,
                    1,
                    false,
                ),
                cached_lines: Vec::new(),
                cached_size: (0, 0),
                cached_ppp_bits: 0,
                cached_orientation: orientation,
                cached_tris: Vec::new(),
                cached_screen_desc: egui_wgpu::ScreenDescriptor {
                    size_in_pixels: [cur_size.0.max(1), cur_size.1.max(1)],
                    pixels_per_point: ppp,
                },
            });
            let needs_rebuild = hud.cached_tris.is_empty()
                || hud.cached_size != cur_size
                || hud.cached_ppp_bits != ppp_bits
                || hud.cached_orientation != orientation
                || hud.cached_lines.as_slice() != lines;

            if needs_rebuild {
                let logical_w = self.config.width as f32 / ppp;
                let logical_h = self.config.height as f32 / ppp;
                let (anchor_x, anchor_y) = match orientation {
                    PhoneOrientation::Portrait => (
                        layout.screen_x0 * logical_w + 10.0,
                        layout.screen_y0 * logical_h + 48.0,
                    ),
                    PhoneOrientation::LandscapeLeft | PhoneOrientation::LandscapeRight => (
                        layout.screen_y0 * logical_w + 14.0,
                        layout.screen_x0 * logical_h + 14.0,
                    ),
                };
                let raw_input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(logical_w, logical_h),
                    )),
                    ..Default::default()
                };
                hud.ctx.set_pixels_per_point(ppp);
                let full_output = hud.ctx.run(raw_input, |ctx| {
                    egui::Area::new(egui::Id::new("idock_live_fps_hud"))
                        .fixed_pos(egui::pos2(anchor_x, anchor_y))
                        .interactable(false)
                        .show(ctx, |ui| {
                            egui::Frame::NONE
                                .fill(egui::Color32::from_rgba_unmultiplied(10, 12, 16, 212))
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    egui::Color32::from_rgba_unmultiplied(120, 210, 255, 85),
                                ))
                                .corner_radius(egui::CornerRadius::same(10))
                                .inner_margin(egui::Margin::symmetric(10, 7))
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    for (idx, line) in lines.iter().enumerate() {
                                        let color = match idx {
                                            0 => egui::Color32::from_rgb(108, 240, 180),
                                            1 => egui::Color32::from_rgb(138, 206, 255),
                                            _ => egui::Color32::from_rgb(232, 236, 242),
                                        };
                                        ui.label(
                                            egui::RichText::new(line)
                                                .monospace()
                                                .size(10.5)
                                                .color(color),
                                        );
                                    }
                                });
                        });
                });
                let tris = hud
                    .ctx
                    .tessellate(full_output.shapes, full_output.pixels_per_point);
                for (id, delta) in &full_output.textures_delta.set {
                    hud.renderer
                        .update_texture(&self.device, &self.queue, *id, delta);
                }
                let screen_desc = egui_wgpu::ScreenDescriptor {
                    size_in_pixels: [self.config.width, self.config.height],
                    pixels_per_point: full_output.pixels_per_point,
                };
                hud.renderer.update_buffers(
                    &self.device,
                    &self.queue,
                    &mut encoder,
                    &tris,
                    &screen_desc,
                );
                hud.cached_lines.clear();
                hud.cached_lines.extend(lines.iter().cloned());
                hud.cached_size = cur_size;
                hud.cached_ppp_bits = ppp_bits;
                hud.cached_orientation = orientation;
                hud.cached_tris = tris;
                hud.cached_screen_desc = screen_desc;
                freed_hud_textures = full_output.textures_delta.free;
            }
            {
                let rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("idock_hud_overlay_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                let mut rpass = rpass.forget_lifetime();
                hud.renderer
                    .render(&mut rpass, &hud.cached_tris, &hud.cached_screen_desc);
            }
        }

        self.queue.submit(Some(encoder.finish()));
        output.present();
        if let Some(ref mut hud) = self.hud_overlay {
            for id in freed_hud_textures {
                hud.renderer.free_texture(&id);
            }
        }
        if let Some(id) = pending_frame_id {
            Ok(idock_core::RenderOutcome::NewFrameSubmitted(id))
        } else if has_uploaded_frame {
            Ok(idock_core::RenderOutcome::RepeatedRedraw)
        } else {
            Ok(idock_core::RenderOutcome::NoFrame)
        }
    }
}

fn tex_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

fn create_frame_textures(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    uniform_buf: &wgpu::Buffer,
    width: u32,
    height: u32,
    format: PixelFormat,
) -> (wgpu::Texture, wgpu::Texture, wgpu::Texture, wgpu::BindGroup) {
    let make_tex = |label, w, h, tex_format| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: tex_format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        })
    };

    // Only allocate full-resolution GPU textures for the active pixel format; keep the inactive
    // format as a tiny 2x2 placeholder (~12 MiB VRAM saved when streaming full-res NV12).
    let (rgba_w, rgba_h, y_w, y_h) = match format {
        PixelFormat::Rgba8 => (width, height, 2, 2),
        PixelFormat::Nv12 => (2, 2, width, height),
    };

    let rgba_tex = make_tex(
        "idock_rgba",
        rgba_w,
        rgba_h,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    );
    let y_tex = make_tex("idock_nv12_y", y_w, y_h, wgpu::TextureFormat::R8Unorm);
    let uv_tex = make_tex(
        "idock_nv12_uv",
        (y_w / 2).max(1),
        (y_h / 2).max(1),
        wgpu::TextureFormat::Rg8Unorm,
    );

    let rgba_view = rgba_tex.create_view(&wgpu::TextureViewDescriptor::default());
    let y_view = y_tex.create_view(&wgpu::TextureViewDescriptor::default());
    let uv_view = uv_tex.create_view(&wgpu::TextureViewDescriptor::default());

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("idock_bind_group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&rgba_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: uniform_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(&y_view),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(&uv_view),
            },
        ],
    });

    (rgba_tex, y_tex, uv_tex, bind_group)
}
