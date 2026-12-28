struct Uniforms {
    aspect: f32,
    is_nv12: f32,
    surface_is_srgb: f32,
    hover_close: f32,
    body_rect: vec4<f32>,    // (x0, y0, x1, y1)
    screen_rect: vec4<f32>,  // (x0, y0, x1, y1)
    flags: vec4<f32>,        // x = premultiplied_alpha, y = framed_mode, z = hover_btn (0=none,1=vol+,2=vol-,3=pwr,4=mute), w = pressed_btn
    extra: vec4<f32>,        // x = orient_mode (0=portrait, 1=landscape_left, 2=landscape_right), y = video_is_landscape (0/1), z = is_limited_range (0=420f full, 1=420v limited), w = is_android (0=iOS, 1=Android)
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
        // Use explicit LOD 0.0 (textures have 1 mip level) so sampling is legal inside
        // non-uniform screen fast-path branches under strict WGSL/Naga validation.
        let y_val = textureSampleLevel(t_y, s_linear, uv, 0.0).r;
        let uv_val = textureSampleLevel(t_uv, s_linear, uv, 0.0).rg;
        // Apple CoreDevice HEVC BT.709: Full-Range (420f: 0..255) vs Limited-Range (420v: 16..235 / 16..240)
        var y = y_val;
        var cb = uv_val.x - 0.5;
        var cr = uv_val.y - 0.5;
        if (u.extra.z > 0.5) {
            y = (y_val - (16.0 / 255.0)) * (255.0 / 219.0);
            cb = (uv_val.x - (128.0 / 255.0)) * (255.0 / 224.0);
            cr = (uv_val.y - (128.0 / 255.0)) * (255.0 / 224.0);
        }
        return vec3<f32>(
            clamp(y + 1.5748 * cr, 0.0, 1.0),
            clamp(y - 0.187324 * cb - 0.468124 * cr, 0.0, 1.0),
            clamp(y + 1.8556 * cb, 0.0, 1.0),
        );
    }
    // t_rgba is Rgba8UnormSrgb -> already linear; keep linear path consistent
    return textureSampleLevel(t_rgba, s_linear, uv, 0.0).rgb;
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

    // Anti-aliasing width (~1.1px)
    let aa = 0.0020;

    // Sample video texture helper coordinates (used only inside screen pixels)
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

    // Fast-path early exit (~85% of window pixels lie strictly inside the OLED screen):
    // skips 4 side-button SDFs, drop shadow, titanium rim, antenna lines, and speaker slit.
    // Even when hovering the close badge (`hover_close > 0.01`), only the tiny top-right
    // corner bounding box needs the full shader pass!
    let in_close_badge_box = u.hover_close > 0.01
        && p.x > (u.screen_rect.z * chassis_aspect - 0.14)
        && p.y < (u.screen_rect.y + 0.14);
    if (d_screen < -aa && !in_close_badge_box) {
        let video_col_raw = sample_video_srgb(tex_uv);
        let video_lin = select(video_col_raw, to_output_rgb(video_col_raw), u.is_nv12 > 0.5);
        return vec4<f32>(video_lin, 1.0);
    }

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

    let is_android = u.extra.w > 0.5;
    let btn_mute   = select(
        render_side_button(p, body_left_x,  0.188, 0.0145, 0.0038, true,  true,  hov > 3.5 && hov < 4.5, prs > 3.5 && prs < 4.5, aa_btn),
        vec4<f32>(0.0, 0.0, 0.0, 0.0),
        is_android,
    );
    let btn_vol_up = render_side_button(p, body_left_x,  0.258, 0.0315, 0.0044, true,  false, hov > 0.5 && hov < 1.5, prs > 0.5 && prs < 1.5, aa_btn);
    let btn_vol_dn = render_side_button(p, body_left_x,  0.340, 0.0315, 0.0044, true,  false, hov > 1.5 && hov < 2.5, prs > 1.5 && prs < 2.5, aa_btn);
    let btn_power  = render_side_button(p, body_right_x, 0.296, 0.0490, 0.0044, false, false, hov > 2.5 && hov < 3.5, prs > 2.5 && prs < 3.5, aa_btn);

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

    // 4. Inner OLED screen (anti-aliased rounded cutout; sample video only for screen pixels)
    let screen_mask = 1.0 - smoothstep(-aa, aa, d_screen);
    if (screen_mask > 0.001) {
        let video_col_raw = sample_video_srgb(tex_uv);
        let video_lin = select(video_col_raw, to_output_rgb(video_col_raw), u.is_nv12 > 0.5);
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
