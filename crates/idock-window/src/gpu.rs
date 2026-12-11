use crate::layout::{PhoneFrameLayout, PhoneOrientation};
use crate::scheduler::PresentModePolicy;
use bytemuck::{Pod, Zeroable};
use idock_core::{IdockError, PixelFormat, Result, VideoFrame};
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
pub(crate) const SHADER_WGSL: &str = r#"
struct Uniforms {
    aspect: f32,
    is_nv12: f32,
    surface_is_srgb: f32,
    hover_close: f32,
    body_rect: vec4<f32>,    // (x0, y0, x1, y1)
    screen_rect: vec4<f32>,  // (x0, y0, x1, y1)
    flags: vec4<f32>,        // x = premultiplied_alpha, y = framed_mode, z = hover_btn (0=none,1=vol+,2=vol-,3=pwr,4=mute), w = pressed_btn
    extra: vec4<f32>,        // x = orient_mode (0=portrait, 1=landscape_left, 2=landscape_right), y = video_is_landscape (0/1)
};

@group(0) @binding(0) var t_rgba: texture_2d<f32>;
@group(0) @binding(1) var s_linear: sampler;
@group(0) @binding(2) var<uniform> u: Uniforms;
@group(0) @binding(3) var t_y: texture_2d<f32>;
@group(0) @binding(4) var t_uv: texture_2d<f32>;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

fn srgb_to_linear_ch(c: f32) -> f32 {
    if (c <= 0.04045) {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

fn to_output_rgb(c: vec3<f32>) -> vec3<f32> {
    if (u.surface_is_srgb > 0.5) {
        return vec3<f32>(
            srgb_to_linear_ch(c.r),
            srgb_to_linear_ch(c.g),
            srgb_to_linear_ch(c.b),
        );
    }
    return c;
}

// Signed distance to an axis-aligned rounded rectangle in aspect-corrected space
fn sd_rounded_box(p: vec2<f32>, center: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let q = abs(p - center) - (half_size - vec2<f32>(radius, radius));
    return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

// Precision-machined 3D brushed Titanium side button shader.
// Returns vec4(linear_rgb, coverage_alpha).
fn render_side_button(
    p: vec2<f32>,
    body_edge_x: f32,
    center_y: f32,
    half_h: f32,
    protrude: f32,
    is_left: bool,
    is_mute: bool,
    hovered: bool,
    pressed: bool,
    aa: f32,
) -> vec4<f32> {
    let eff_protrude = select(protrude, max(protrude - 0.0020, 0.0014), pressed);
    // Tuck inner half inside the titanium body rail so the button emerges cleanly from the frame
    let tuck = 0.0042;
    let half_w = (eff_protrude + tuck) * 0.5;
    let cx = select(
        body_edge_x + (eff_protrude - tuck) * 0.5,
        body_edge_x - (eff_protrude - tuck) * 0.5,
        is_left,
    );
    let corner_r = min(0.0023, eff_protrude * 0.58);
    let d = sd_rounded_box(p, vec2<f32>(cx, center_y), vec2<f32>(half_w, half_h), corner_r);
    let mask = 1.0 - smoothstep(-aa, aa, d);
    if (mask <= 0.001) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    // Local coordinates: u_out in [0=frame seam .. 1=outer tip], v_len in [-1=top .. +1=bottom]
    let u_out = select(
        clamp((p.x - body_edge_x) / max(eff_protrude, 0.001), 0.0, 1.0),
        clamp((body_edge_x - p.x) / max(eff_protrude, 0.001), 0.0, 1.0),
        is_left,
    );
    let v_len = clamp((p.y - center_y) / max(half_h, 0.001), -1.0, 1.0);

    // Base brushed Titanium vertical gradient (lit subtly from above)
    var srgb = mix(vec3<f32>(0.37, 0.38, 0.41), vec3<f32>(0.19, 0.20, 0.22), v_len * 0.5 + 0.5);

    // 3D cylindrical horizontal profile: dark contact seam -> polished metallic ridge -> crisp outer edge
    let seam_ao = mix(0.42, 1.0, smoothstep(0.0, 0.28, u_out));
    let t_ridge = (u_out - 0.58) / 0.26;
    let ridge_spec = exp(-(t_ridge * t_ridge)) * 0.22;
    let outer_rim = mix(1.0, 0.68, smoothstep(0.76, 1.0, u_out));

    // Machined top & bottom chamfer specular highlights
    let t_top = (v_len + 0.80) / 0.15;
    let t_bot = (v_len - 0.82) / 0.14;
    let top_chamfer = exp(-(t_top * t_top)) * 0.36 * smoothstep(0.10, 0.65, u_out);
    let bot_chamfer = exp(-(t_bot * t_bot)) * 0.11 * smoothstep(0.15, 0.70, u_out);
    let bot_shadow = mix(1.0, 0.62, smoothstep(0.84, 1.0, v_len));

    srgb = (srgb * seam_ao + vec3<f32>(ridge_spec + top_chamfer + bot_chamfer)) * outer_rim * bot_shadow;

    // Subtle tactile center groove on Mute / Action switch
    if (is_mute) {
        let t_grv = v_len / 0.16;
        let groove = exp(-(t_grv * t_grv)) * 0.20 * smoothstep(0.35, 0.85, u_out);
        srgb = srgb * (1.0 - groove);
    }

    // Refined hover glint & tactile press darkening
    if (hovered) {
        srgb = srgb + vec3<f32>(0.13, 0.14, 0.17);
    }
    if (pressed) {
        srgb = srgb * 0.84;
    }

    return vec4<f32>(to_output_rgb(clamp(srgb, vec3<f32>(0.0), vec3<f32>(1.0))), mask);
}

fn sample_video_srgb(uv: vec2<f32>) -> vec3<f32> {
    if (u.is_nv12 > 0.5) {
        let y_val = textureSample(t_y, s_linear, uv).r;
        let uv_val = textureSample(t_uv, s_linear, uv).rg;
        // Apple CoreDevice HEVC BT.709 Full-Range (0..255)
        let y = y_val;
        let cb = uv_val.x - 0.5;
        let cr = uv_val.y - 0.5;
        return vec3<f32>(
            clamp(y + 1.5748 * cr, 0.0, 1.0),
            clamp(y - 0.187324 * cb - 0.468124 * cr, 0.0, 1.0),
            clamp(y + 1.8556 * cb, 0.0, 1.0),
        );
    }
    // t_rgba is Rgba8UnormSrgb -> already linear; keep linear path consistent
    return textureSample(t_rgba, s_linear, uv).rgb;
}

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VsOut {
    var positions = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0,  1.0),
    );
    var uvs = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 0.0),
    );

    let p = positions[idx];
    var out: VsOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = uvs[idx];
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let orient = u.extra.x;
    let is_land = orient > 0.5;
    let chassis_aspect = select(u.aspect, 1.0 / max(u.aspect, 0.01), is_land);

    // Map window UV into canonical portrait chassis UV (0..1) so body, bezel, buttons,
    // antenna lines, and earpiece slit all rotate seamlessly 90 degrees with the phone.
    var p_uv = in.uv;
    if (orient > 0.5 && orient < 1.5) {
        // LandscapeLeft: Dynamic Island on left edge, Volume buttons on bottom, Power on top
        p_uv = vec2<f32>(1.0 - in.uv.y, in.uv.x);
    } else if (orient >= 1.5) {
        // LandscapeRight: Dynamic Island on right edge, Volume buttons on top, Power on bottom
        p_uv = vec2<f32>(in.uv.y, 1.0 - in.uv.x);
    }

    let p = vec2<f32>(p_uv.x * chassis_aspect, p_uv.y);

    // Inner OLED screen geometry (Apple concentric corner radii: body_r = screen_r + bezel)
    let s_center = vec2<f32>(
        (u.screen_rect.x + u.screen_rect.z) * 0.5 * chassis_aspect,
        (u.screen_rect.y + u.screen_rect.w) * 0.5,
    );
    let s_half = vec2<f32>(
        (u.screen_rect.z - u.screen_rect.x) * 0.5 * chassis_aspect,
        (u.screen_rect.w - u.screen_rect.y) * 0.5,
    );
    let s_radius = s_half.x * 0.255;
    let d_screen = sd_rounded_box(p, s_center, s_half, s_radius);

    // Body geometry in aspect-corrected space (concentric with OLED screen)
    let b_center = vec2<f32>(
        (u.body_rect.x + u.body_rect.z) * 0.5 * chassis_aspect,
        (u.body_rect.y + u.body_rect.w) * 0.5,
    );
    let b_half = vec2<f32>(
        (u.body_rect.z - u.body_rect.x) * 0.5 * chassis_aspect,
        (u.body_rect.w - u.body_rect.y) * 0.5,
    );
    let b_radius = s_radius + (b_half.x - s_half.x);
    let d_body = sd_rounded_box(p, b_center, b_half, b_radius);

    // Precision-machined slim side buttons (real iPhone Pro proportions, ~3.5px protrusion)
    let body_left_x = u.body_rect.x * chassis_aspect;
    let body_right_x = u.body_rect.z * chassis_aspect;

    let hov = u.flags.z;
    let prs = u.flags.w;
    let aa_btn = 0.0014;

    let btn_mute   = render_side_button(p, body_left_x,  0.188, 0.0145, 0.0038, true,  true,  hov > 3.5 && hov < 4.5, prs > 3.5 && prs < 4.5, aa_btn);
    let btn_vol_up = render_side_button(p, body_left_x,  0.258, 0.0315, 0.0044, true,  false, hov > 0.5 && hov < 1.5, prs > 0.5 && prs < 1.5, aa_btn);
    let btn_vol_dn = render_side_button(p, body_left_x,  0.340, 0.0315, 0.0044, true,  false, hov > 1.5 && hov < 2.5, prs > 1.5 && prs < 2.5, aa_btn);
    let btn_power  = render_side_button(p, body_right_x, 0.296, 0.0490, 0.0044, false, false, hov > 2.5 && hov < 3.5, prs > 2.5 && prs < 3.5, aa_btn);

    // Sample video texture inside screen UV:
    // - If video is already landscape (width > height) and chassis is landscape, keep video upright.
    // - If video is portrait and chassis is manually rotated, rotate video with the chassis.
    let screen_uv = clamp(
        (p_uv - u.screen_rect.xy) / (u.screen_rect.zw - u.screen_rect.xy),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
    );
    var tex_uv = screen_uv;
    if (u.extra.y > 0.5) {
        if (orient > 0.5 && orient < 1.5) {
            tex_uv = vec2<f32>(screen_uv.y, 1.0 - screen_uv.x);
        } else if (orient >= 1.5) {
            tex_uv = vec2<f32>(1.0 - screen_uv.y, screen_uv.x);
        }
    }
    let video_col_raw = sample_video_srgb(tex_uv);
    let video_lin = select(video_col_raw, to_output_rgb(video_col_raw), u.is_nv12 > 0.5);

    // Anti-aliasing width (~1.1px)
    let aa = 0.0020;

    // 1. Soft drop shadow around phone silhouette
    let shadow_alpha = smoothstep(0.018, 0.0, d_body) * 0.30;
    var out_rgb = vec3<f32>(0.0, 0.0, 0.0);
    var out_a = shadow_alpha;

    // 2. Side hardware buttons (drawn behind titanium rail so inner seam tucks cleanly into frame)
    if (btn_mute.a > 0.001) {
        out_rgb = mix(out_rgb, btn_mute.rgb, btn_mute.a);
        out_a = max(out_a, btn_mute.a);
    }
    if (btn_vol_up.a > 0.001) {
        out_rgb = mix(out_rgb, btn_vol_up.rgb, btn_vol_up.a);
        out_a = max(out_a, btn_vol_up.a);
    }
    if (btn_vol_dn.a > 0.001) {
        out_rgb = mix(out_rgb, btn_vol_dn.rgb, btn_vol_dn.a);
        out_a = max(out_a, btn_vol_dn.a);
    }
    if (btn_power.a > 0.001) {
        out_rgb = mix(out_rgb, btn_power.rgb, btn_power.a);
        out_a = max(out_a, btn_power.a);
    }

    // 3. Outer Space-Black Titanium rail + antenna bands + inner black OLED bezel
    let body_mask = 1.0 - smoothstep(-aa, aa, d_body);
    if (body_mask > 0.001) {
        // Metallic titanium band along the outer 0.0090 of the phone body
        let rim_factor = smoothstep(-0.0092, -0.0012, d_body);
        let grad = 0.5 + 0.5 * sin((p_uv.x * 3.0 + p_uv.y * 2.2) * 3.14159);
        var titanium_srgb = mix(vec3<f32>(0.22, 0.23, 0.25), vec3<f32>(0.44, 0.46, 0.50), grad * 0.78);
        // Subtle authentic iPhone Pro antenna resin lines on side rails
        let near_side = step(0.15, abs(p_uv.x - 0.5));
        let t_ant_top = (p_uv.y - 0.095) / 0.0016;
        let t_ant_bot = (p_uv.y - 0.905) / 0.0016;
        let ant_top = exp(-(t_ant_top * t_ant_top));
        let ant_bot = exp(-(t_ant_bot * t_ant_bot));
        let ant_mask = max(ant_top, ant_bot) * near_side * rim_factor;
        titanium_srgb = mix(titanium_srgb, vec3<f32>(0.11, 0.115, 0.125), ant_mask * 0.75);

        // Subtle crisp outer highlight ring
        let highlight = smoothstep(-0.0040, -0.0018, d_body) * (1.0 - smoothstep(-0.0018, 0.0, d_body));
        let bezel_srgb = vec3<f32>(0.026, 0.028, 0.032);
        var chassis_srgb = mix(bezel_srgb, titanium_srgb, rim_factor) + vec3<f32>(highlight * 0.17);

        // Sleek recessed earpiece speaker slit centered in the top bezel
        let spk_y = (u.body_rect.y + u.screen_rect.y) * 0.5 + 0.0010;
        let d_spk = sd_rounded_box(p, vec2<f32>(b_center.x, spk_y), vec2<f32>(0.036, 0.0017), 0.0014);
        let spk_mask = 1.0 - smoothstep(-0.0009, 0.0009, d_spk);
        chassis_srgb = mix(chassis_srgb, vec3<f32>(0.11, 0.12, 0.13), spk_mask * 0.85);

        let chassis_lin = to_output_rgb(chassis_srgb);
        out_rgb = mix(out_rgb, chassis_lin, body_mask);
        out_a = max(out_a, body_mask);
    }

    // 4. Inner OLED screen (anti-aliased rounded cutout)
    let screen_mask = 1.0 - smoothstep(-aa, aa, d_screen);
    if (screen_mask > 0.001) {
        out_rgb = mix(out_rgb, video_lin, screen_mask);
        out_a = max(out_a, screen_mask);
    }

    // 5. Clean hover-only floating close badge (always at window top-right corner)
    if (u.hover_close > 0.01) {
        let p_close = select(
            vec2<f32>(in.uv.x * u.aspect, in.uv.y),
            vec2<f32>(in.uv.x, in.uv.y * chassis_aspect),
            is_land,
        );
        let close_c = select(
            vec2<f32>(0.942 * u.aspect, 0.028),
            vec2<f32>(0.972, 0.058 * chassis_aspect),
            is_land,
        );
        let d_close = length(p_close - close_c) - 0.0145;
        let close_bg = (1.0 - smoothstep(-aa, aa, d_close)) * u.hover_close * 0.94;
        if (close_bg > 0.001) {
            let pill_srgb = vec3<f32>(0.90, 0.25, 0.23);
            let cp = p_close - close_c;
            let x1 = abs(cp.x - cp.y) * 0.7071;
            let x2 = abs(cp.x + cp.y) * 0.7071;
            let x_box = max(abs(cp.x), abs(cp.y)) - 0.0056;
            let d_cross = max(min(x1, x2) - 0.0015, x_box);
            let cross_mask = 1.0 - smoothstep(-0.0009, 0.0009, d_cross);
            let close_col = mix(to_output_rgb(pill_srgb), to_output_rgb(vec3<f32>(1.0, 1.0, 1.0)), cross_mask);
            out_rgb = mix(out_rgb, close_col, close_bg);
            out_a = max(out_a, close_bg);
        }
    }

    // Premultiply RGB by alpha when swapchain uses PreMultiplied compositing
    if (u.flags.x > 0.5) {
        out_rgb = out_rgb * out_a;
    }

    return vec4<f32>(out_rgb, out_a);
}
"#;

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
    active_format: PixelFormat,
    premultiplied: bool,
    adapter_name: String,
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
            let Some(adapter) = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::LowPower,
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

        let (rgba_texture, y_texture, uv_texture, bind_group) =
            create_frame_textures(&device, &bind_group_layout, &sampler, &uniform_buf, 2, 2);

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
            active_format: PixelFormat::Rgba8,
            premultiplied,
            adapter_name,
        })
    }

    pub fn adapter_name(&self) -> &str {
        &self.adapter_name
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
        if self.tex_size != (frame.width, frame.height) {
            let (rgba, y, uv, bg) = create_frame_textures(
                &self.device,
                &self.bind_group_layout,
                &self.sampler,
                &self.uniform_buf,
                frame.width,
                frame.height,
            );
            self.rgba_texture = rgba;
            self.y_texture = y;
            self.uv_texture = uv;
            self.bind_group = bg;
            self.tex_size = (frame.width, frame.height);
        }

        self.active_format = frame.format;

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
                let y_len = (frame.width * frame.height) as usize;
                let uv_w = (frame.width / 2).max(1);
                let uv_h = (frame.height / 2).max(1);
                let uv_len = (uv_w * uv_h * 2) as usize;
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
                        bytes_per_row: Some(frame.width),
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
                        bytes_per_row: Some(uv_w * 2),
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
            extra: [orientation.as_shader_f32(), video_is_landscape, 0.0, 0.0],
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

        self.queue.submit(Some(encoder.finish()));
        output.present();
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
) -> (wgpu::Texture, wgpu::Texture, wgpu::Texture, wgpu::BindGroup) {
    let make_tex = |label, w, h, format| {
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
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        })
    };

    let rgba_tex = make_tex(
        "idock_rgba",
        width,
        height,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    );
    let y_tex = make_tex("idock_nv12_y", width, height, wgpu::TextureFormat::R8Unorm);
    let uv_tex = make_tex(
        "idock_nv12_uv",
        (width / 2).max(1),
        (height / 2).max(1),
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
