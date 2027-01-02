/* Functions useful for debugging:

// A heat map color for debugging (blue -> cyan -> green -> yellow -> red).
fn heat_map_color(value: f32, minValue: f32, maxValue: f32, position: vec2<f32>) -> vec4<f32> {
    // Normalize value to 0-1 range
    let t = clamp((value - minValue) / (maxValue - minValue), 0.0, 1.0);

    // Heat map color calculation
    let r = t * t;
    let g = 4.0 * t * (1.0 - t);
    let b = (1.0 - t) * (1.0 - t);
    let heat_color = vec3<f32>(r, g, b);

    // Create a checkerboard pattern (black and white)
    let sum = floor(position.x / 3) + floor(position.y / 3);
    let is_odd = fract(sum * 0.5); // 0.0 for even, 0.5 for odd
    let checker_value = is_odd * 2.0; // 0.0 for even, 1.0 for odd
    let checker_color = vec3<f32>(checker_value);

    // Determine if value is in range (1.0 if in range, 0.0 if out of range)
    let in_range = step(minValue, value) * step(value, maxValue);

    // Mix checkerboard and heat map based on whether value is in range
    let final_color = mix(checker_color, heat_color, in_range);

    return vec4<f32>(final_color, 1.0);
}

*/

// Contrast and gamma correction adapted from https://github.com/microsoft/terminal/blob/1283c0f5b99a2961673249fa77c6b986efb5086c/src/renderer/atlas/dwrite.hlsl
// Copyright (c) Microsoft Corporation.
// Licensed under the MIT license.
fn color_brightness(color: vec3<f32>) -> f32 {
    // REC. 601 luminance coefficients for perceived brightness
    return dot(color, vec3<f32>(0.30, 0.59, 0.11));
}

fn light_on_dark_contrast(enhancedContrast: f32, color: vec3<f32>) -> f32 {
    let brightness = color_brightness(color);
    let multiplier = saturate(4.0 * (0.75 - brightness));
    return enhancedContrast * multiplier;
}

fn enhance_contrast(alpha: f32, k: f32) -> f32 {
    return alpha * (k + 1.0) / (alpha * k + 1.0);
}

fn enhance_contrast3(alpha: vec3<f32>, k: f32) -> vec3<f32> {
    return alpha * (k + 1.0) / (alpha * k + 1.0);
}

fn apply_alpha_correction(a: f32, b: f32, g: vec4<f32>) -> f32 {
    let brightness_adjustment = g.x * b + g.y;
    let correction = brightness_adjustment * a + (g.z * b + g.w);
    return a + a * (1.0 - a) * correction;
}

// Coverage as text takes it, or as it is where `glyph_correction` says so.
fn glyph_alpha(sample: f32, correction: vec2<f32>) -> f32 {
    return select(apply_alpha_correction(enhance_contrast(sample, correction.x), correction.y, gamma_params.gamma_ratios),
        sample, correction.x < 0.0);
}

// A tile padded by gpui's `EXACT` holds a shadow's blur, not a letter.
fn glyph_correction(color: vec3<f32>, padding: u32) -> vec2<f32> {
    return select(vec2<f32>(light_on_dark_contrast(gamma_params.grayscale_enhanced_contrast, color), color_brightness(color)),
        vec2<f32>(-1.0, 0.0), padding == 1u);
}

fn apply_alpha_correction3(a: vec3<f32>, b: vec3<f32>, g: vec4<f32>) -> vec3<f32> {
    let brightness_adjustment = g.x * b + g.y;
    let correction = brightness_adjustment * a + (g.z * b + g.w);
    return a + a * (1.0 - a) * correction;
}

fn apply_contrast_and_gamma_correction3(sample: vec3<f32>, color: vec3<f32>, enhanced_contrast_factor: f32, gamma_ratios: vec4<f32>) -> vec3<f32> {
    let enhanced_contrast = light_on_dark_contrast(enhanced_contrast_factor, color);

    let contrasted = enhance_contrast3(sample, enhanced_contrast);
    return apply_alpha_correction3(contrasted, color, gamma_ratios);
}

struct GlobalParams {
    viewport_size: vec2<f32>,
    premultiplied_alpha: u32,
    pad: u32,
    // Per projection slot: the homography's rows, then its inverse's; `w`s carry the slot's light.
    // Named rows, not an array: some GL translators crash on an indexed array in a uniform block.
    p0: vec4<f32>,
    p1: vec4<f32>,
    p2: vec4<f32>,
    p3: vec4<f32>,
    p4: vec4<f32>,
    p5: vec4<f32>,
    p6: vec4<f32>,
    p7: vec4<f32>,
    p8: vec4<f32>,
    p9: vec4<f32>,
    p10: vec4<f32>,
    p11: vec4<f32>,
    p12: vec4<f32>,
    p13: vec4<f32>,
    p14: vec4<f32>,
    p15: vec4<f32>,
    p16: vec4<f32>,
    p17: vec4<f32>,
    p18: vec4<f32>,
    p19: vec4<f32>,
    p20: vec4<f32>,
    p21: vec4<f32>,
    p22: vec4<f32>,
    p23: vec4<f32>,
    p24: vec4<f32>,
    p25: vec4<f32>,
    p26: vec4<f32>,
    p27: vec4<f32>,
    p28: vec4<f32>,
    p29: vec4<f32>,
    p30: vec4<f32>,
    p31: vec4<f32>,
    p32: vec4<f32>,
    p33: vec4<f32>,
    p34: vec4<f32>,
    p35: vec4<f32>,
    p36: vec4<f32>,
    p37: vec4<f32>,
    p38: vec4<f32>,
    p39: vec4<f32>,
    p40: vec4<f32>,
    p41: vec4<f32>,
    p42: vec4<f32>,
    p43: vec4<f32>,
    p44: vec4<f32>,
    p45: vec4<f32>,
    p46: vec4<f32>,
    p47: vec4<f32>,
}

struct GammaParams {
    gamma_ratios: vec4<f32>,
    grayscale_enhanced_contrast: f32,
    subpixel_enhanced_contrast: f32,
    is_bgr: u32,
    pad: u32,
}

@group(0) @binding(0) var<uniform> globals: GlobalParams;
@group(0) @binding(1) var<uniform> gamma_params: GammaParams;
@group(2) @binding(0) var t_sprite: texture_2d<f32>;
@group(2) @binding(1) var s_sprite: sampler;

const M_PI_F: f32 = 3.1415926;
const GRAYSCALE_FACTORS: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);

struct Bounds {
    origin: vec2<f32>,
    size: vec2<f32>,
}

struct Corners {
    top_left: f32,
    top_right: f32,
    bottom_right: f32,
    bottom_left: f32,
}

struct Fade {
    top: f32,
    top_len: f32,
    bottom: f32,
    bottom_len: f32,
    left: f32,
    left_len: f32,
    right: f32,
    right_len: f32,
}

struct Edges {
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
}

struct Hsla {
    h: f32,
    s: f32,
    l: f32,
    a: f32,
}

struct LinearColorStop {
    color: Hsla,
    percentage: f32,
}

struct Background {
    // 0u is Solid
    // 1u is LinearGradient
    // 2u is PatternSlash
    // 3u is Checkerboard
    tag: u32,
    // 0u is sRGB linear color
    // 1u is Oklab color
    color_space: u32,
    solid: Hsla,
    gradient_angle_or_pattern_height: f32,
    colors: array<LinearColorStop, 2>,
    pad: u32,
}

struct AtlasTextureId {
    index: u32,
    kind: u32,
}

struct AtlasBounds {
    origin: vec2<i32>,
    size: vec2<i32>,
}

struct AtlasTile {
    texture_id: AtlasTextureId,
    tile_id: u32,
    padding: u32,
    bounds: AtlasBounds,
}

struct TransformationMatrix {
    rotation_scale: mat2x2<f32>,
    translation: vec2<f32>,
}

fn to_device_position_impl(position: vec2<f32>) -> vec4<f32> {
    let device_position = position / globals.viewport_size * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0);
    return vec4<f32>(device_position, 0.0, 1.0);
}

// A projection slot's rows (1..=8): the homography `h*`, then its inverse `i*`.
struct Projection {
    h0: vec4<f32>,
    h1: vec4<f32>,
    h2: vec4<f32>,
    i0: vec4<f32>,
    i1: vec4<f32>,
    i2: vec4<f32>,
}

fn projection(slot: u32) -> Projection {
    switch slot {
        case 1u: { return Projection(globals.p0, globals.p1, globals.p2, globals.p3, globals.p4, globals.p5); }
        case 2u: { return Projection(globals.p6, globals.p7, globals.p8, globals.p9, globals.p10, globals.p11); }
        case 3u: { return Projection(globals.p12, globals.p13, globals.p14, globals.p15, globals.p16, globals.p17); }
        case 4u: { return Projection(globals.p18, globals.p19, globals.p20, globals.p21, globals.p22, globals.p23); }
        case 5u: { return Projection(globals.p24, globals.p25, globals.p26, globals.p27, globals.p28, globals.p29); }
        case 6u: { return Projection(globals.p30, globals.p31, globals.p32, globals.p33, globals.p34, globals.p35); }
        case 7u: { return Projection(globals.p36, globals.p37, globals.p38, globals.p39, globals.p40, globals.p41); }
        default: { return Projection(globals.p42, globals.p43, globals.p44, globals.p45, globals.p46, globals.p47); }
    }
}

// `position` drawn through projection `slot` (0: flat), as a clip position whose `w` makes the
// varyings interpolate in perspective.
fn project_clip(position: vec2<f32>, slot: u32) -> vec4<f32> {
    if (slot == 0u) {
        return to_device_position_impl(position);
    }
    let r = projection(slot);
    let v = vec3<f32>(position, 1.0);
    let w = dot(r.h2.xyz, v);
    let p = vec2<f32>(dot(r.h0.xyz, v), dot(r.h1.xyz, v)) / w;
    return to_device_position_impl(p) * w;
}

// The flat position a fragment of projection `slot` was painted at.
fn unproject(position: vec2<f32>, slot: u32) -> vec2<f32> {
    if (slot == 0u) {
        return position;
    }
    let r = projection(slot);
    let v = vec3<f32>(position, 1.0);
    let w = dot(r.i2.xyz, v);
    return vec2<f32>(dot(r.i0.xyz, v), dot(r.i1.xyz, v)) / w;
}

// A `projected_sheen` quad's light at `point`: a specular streak and a glare that sweep against
// the light's centre, and a rim on the edges leaning toward it, scaled by the light's strength.
fn sheen_alpha(point: vec2<f32>, bounds: Bounds, radii: Corners, slot: u32) -> f32 {
    if (slot == 0u) {
        return 0.0;
    }
    let r = projection(slot);
    let at = vec2<f32>(r.h0.w, r.h1.w);
    let strength = r.h2.w;
    let lean = vec2<f32>(r.i0.w, r.i1.w);
    let size = max(bounds.size, vec2<f32>(1.0));
    let p = point - bounds.origin;
    // A 110 degree band over a field 2.5 times the quad, as CSS positions it.
    let dir = vec2<f32>(0.9397, 0.3420);
    let t = abs(dot(p - size * (1.25 - 1.5 * at), dir)) / (2.5 * dot(size, dir));
    let streak = select(select(0.0, mix(0.08, 0.0, (t - 0.05) / 0.13), t < 0.18), mix(0.38, 0.08, t / 0.05), t < 0.05);
    let s = length(p - size * (1.0 - at)) / length(size);
    let glare = select(select(0.0, mix(0.008, 0.0, (s - 0.35) / 0.25), s < 0.6), mix(0.065, 0.008, s / 0.35), s < 0.35);
    let edge = max(-quad_sdf(point, bounds, radii), 0.0);
    let n = (p - size * 0.5) / (size * 0.5);
    let facing = max(dot(n / max(length(n), 1e-4), lean), 0.0);
    let rim = exp(-edge / 1.5) * facing * 0.3;
    return (streak * 0.42 + glare * 0.5 + rim) * strength;
}

fn to_device_position(unit_vertex: vec2<f32>, bounds: Bounds) -> vec4<f32> {
    let position = unit_vertex * vec2<f32>(bounds.size) + bounds.origin;
    return to_device_position_impl(position);
}

fn to_device_position_transformed(unit_vertex: vec2<f32>, bounds: Bounds, transform: TransformationMatrix) -> vec4<f32> {
    let position = unit_vertex * vec2<f32>(bounds.size) + bounds.origin;
    //Note: Rust side stores it as row-major, so transposing here
    let transformed = transpose(transform.rotation_scale) * position + transform.translation;
    return to_device_position_impl(transformed);
}

fn to_tile_position(unit_vertex: vec2<f32>, tile: AtlasTile) -> vec2<f32> {
  let atlas_size = vec2<f32>(textureDimensions(t_sprite, 0));
  return (vec2<f32>(tile.bounds.origin) + unit_vertex * vec2<f32>(tile.bounds.size)) / atlas_size;
}

fn distance_from_clip_rect_impl(position: vec2<f32>, clip_bounds: Bounds) -> vec4<f32> {
    let tl = position - clip_bounds.origin;
    let br = clip_bounds.origin + clip_bounds.size - position;
    return vec4<f32>(tl.x, br.x, tl.y, br.y);
}

fn distance_from_clip_rect(unit_vertex: vec2<f32>, bounds: Bounds, clip_bounds: Bounds) -> vec4<f32> {
    let position = unit_vertex * vec2<f32>(bounds.size) + bounds.origin;
    return distance_from_clip_rect_impl(position, clip_bounds);
}

fn distance_from_clip_rect_transformed(unit_vertex: vec2<f32>, bounds: Bounds, clip_bounds: Bounds, transform: TransformationMatrix) -> vec4<f32> {
    let position = unit_vertex * vec2<f32>(bounds.size) + bounds.origin;
    let transformed = transpose(transform.rotation_scale) * position + transform.translation;
    return distance_from_clip_rect_impl(transformed, clip_bounds);
}

// https://gamedev.stackexchange.com/questions/92015/optimized-linear-to-srgb-glsl
fn srgb_to_linear(srgb: vec3<f32>) -> vec3<f32> {
    let cutoff = srgb < vec3<f32>(0.04045);
    // The curve without its power, the dearest thing a gradient does on a phone: this quartic
    // stays within a sixteenth of an 8-bit step of it.
    let higher = (((-0.08400726 * srgb + 0.4615051) * srgb + 0.60143437) * srgb + 0.01935691) * srgb + 0.00156765;
    let lower = srgb / vec3<f32>(12.92);
    return select(higher, lower, cutoff);
}

fn srgb_to_linear_component(a: f32) -> f32 {
    let cutoff = a < 0.04045;
    let higher = pow((a + 0.055) / 1.055, 2.4);
    let lower = a / 12.92;
    return select(higher, lower, cutoff);
}

fn linear_to_srgb(linear: vec3<f32>) -> vec3<f32> {
    let cutoff = linear < vec3<f32>(0.0031308);
    let higher = vec3<f32>(1.055) * pow(linear, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    let lower = linear * vec3<f32>(12.92);
    return select(higher, lower, cutoff);
}

/// Convert a linear color to sRGBA space.
fn linear_to_srgba(color: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(linear_to_srgb(color.rgb), color.a);
}

/// Convert a sRGBA color to linear space.
fn srgba_to_linear(color: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(srgb_to_linear(color.rgb), color.a);
}

/// Hsla to linear RGBA conversion.
fn hsla_to_rgba(hsla: Hsla) -> vec4<f32> {
    let h = hsla.h * 6.0; // Now, it's an angle but scaled in [0, 6) range
    let s = hsla.s;
    let l = hsla.l;
    let a = hsla.a;

    let c = (1.0 - abs(2.0 * l - 1.0)) * s;
    let x = c * (1.0 - abs(h % 2.0 - 1.0));
    let m = l - c / 2.0;
    var color = vec3<f32>(m);

    if (h >= 0.0 && h < 1.0) {
        color.r += c;
        color.g += x;
    } else if (h >= 1.0 && h < 2.0) {
        color.r += x;
        color.g += c;
    } else if (h >= 2.0 && h < 3.0) {
        color.g += c;
        color.b += x;
    } else if (h >= 3.0 && h < 4.0) {
        color.g += x;
        color.b += c;
    } else if (h >= 4.0 && h < 5.0) {
        color.r += x;
        color.b += c;
    } else {
        color.r += c;
        color.b += x;
    }

    return vec4<f32>(color, a);
}

/// Convert a linear sRGB to Oklab space.
/// Reference: https://bottosson.github.io/posts/oklab/#converting-from-linear-srgb-to-oklab
fn linear_srgb_to_oklab(color: vec4<f32>) -> vec4<f32> {
	let l = 0.4122214708 * color.r + 0.5363325363 * color.g + 0.0514459929 * color.b;
	let m = 0.2119034982 * color.r + 0.6806995451 * color.g + 0.1073969566 * color.b;
	let s = 0.0883024619 * color.r + 0.2817188376 * color.g + 0.6299787005 * color.b;

	let l_ = pow(l, 1.0 / 3.0);
	let m_ = pow(m, 1.0 / 3.0);
	let s_ = pow(s, 1.0 / 3.0);

	return vec4<f32>(
		0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
		1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
		0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
		color.a
	);
}

/// Convert an Oklab color to linear sRGB space.
fn oklab_to_linear_srgb(color: vec4<f32>) -> vec4<f32> {
	let l_ = color.r + 0.3963377774 * color.g + 0.2158037573 * color.b;
	let m_ = color.r - 0.1055613458 * color.g - 0.0638541728 * color.b;
	let s_ = color.r - 0.0894841775 * color.g - 1.2914855480 * color.b;

	let l = l_ * l_ * l_;
	let m = m_ * m_ * m_;
	let s = s_ * s_ * s_;

	return vec4<f32>(
		4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
		-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
		-0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
		color.a
	);
}

fn over(below: vec4<f32>, above: vec4<f32>) -> vec4<f32> {
    let alpha = above.a + below.a * (1.0 - above.a);
    let color = (above.rgb * above.a + below.rgb * below.a * (1.0 - above.a)) / alpha;
    return vec4<f32>(color, alpha);
}

// A standard gaussian function, used for weighting samples
fn gaussian(x: f32, sigma: f32) -> f32{
    return exp(-(x * x) / (2.0 * sigma * sigma)) / (sqrt(2.0 * M_PI_F) * sigma);
}

// This approximates the error function, needed for the gaussian integral
fn erf(v: vec2<f32>) -> vec2<f32> {
    let s = sign(v);
    let a = abs(v);
    let r1 = 1.0 + (0.278393 + (0.230389 + (0.000972 + 0.078108 * a) * a) * a) * a;
    let r2 = r1 * r1;
    return s - s / (r2 * r2);
}

fn blur_along_x(x: f32, y: f32, sigma: f32, corner: f32, half_size: vec2<f32>) -> f32 {
  let delta = min(half_size.y - corner - abs(y), 0.0);
  let curved = half_size.x - corner + sqrt(max(0.0, corner * corner - delta * delta));
  let integral = 0.5 + 0.5 * erf((x + vec2<f32>(-curved, curved)) * (sqrt(0.5) / sigma));
  return integral.y - integral.x;
}

// Selects corner radius based on quadrant.
fn pick_corner_radius(center_to_point: vec2<f32>, radii: Corners) -> f32 {
    if (center_to_point.x < 0.0) {
        if (center_to_point.y < 0.0) {
            return radii.top_left;
        } else {
            return radii.bottom_left;
        }
    } else {
        if (center_to_point.y < 0.0) {
            return radii.top_right;
        } else {
            return radii.bottom_right;
        }
    }
}

// Signed distance of the point to the quad's border - positive outside the
// border, and negative inside.
//
// See comments on similar code using `quad_sdf_impl` in `fs_quad` for
// explanation.
fn quad_sdf(point: vec2<f32>, bounds: Bounds, corner_radii: Corners) -> f32 {
    let half_size = bounds.size / 2.0;
    let center = bounds.origin + half_size;
    let center_to_point = point - center;
    let corner_radius = pick_corner_radius(center_to_point, corner_radii);
    let corner_to_point = abs(center_to_point) - half_size;
    let corner_center_to_point = corner_to_point + corner_radius;
    return quad_sdf_impl(corner_center_to_point, corner_radius);
}

fn quad_sdf_impl(corner_center_to_point: vec2<f32>, corner_radius: f32) -> f32 {
    if (corner_radius == 0.0) {
        // Fast path for unrounded corners.
        return max(corner_center_to_point.x, corner_center_to_point.y);
    } else {
        // Signed distance of the point from a quad that is inset by corner_radius.
        // It is negative inside this quad, and positive outside.
        let signed_distance_to_inset_quad =
            // 0 inside the inset quad, and positive outside.
            length(max(vec2<f32>(0.0), corner_center_to_point)) +
            // 0 outside the inset quad, and negative inside.
            min(0.0, max(corner_center_to_point.x, corner_center_to_point.y));

        return signed_distance_to_inset_quad - corner_radius;
    }
}

// Abstract away the final color transformation based on the
// target alpha compositing mode.
fn blend_color(color: vec4<f32>, alpha_factor: f32) -> vec4<f32> {
    let alpha = color.a * alpha_factor;
    let multiplier = select(1.0, alpha, globals.premultiplied_alpha != 0u);
    return vec4<f32>(color.rgb * multiplier, alpha);
}

// Coverage of a content mask at `point`: its rounding, antialiased, times its edge fades.
fn mask_alpha(point: vec2<f32>, bounds: Bounds, radii: Corners, fade: Fade) -> f32 {
    var alpha = 1.0;
    if (fade.top_len > 0.0) {
        alpha *= saturate((point.y - fade.top) / fade.top_len);
    }
    if (fade.bottom_len > 0.0) {
        alpha *= saturate((fade.bottom - point.y) / fade.bottom_len);
    }
    if (fade.left_len > 0.0) {
        alpha *= saturate((point.x - fade.left) / fade.left_len);
    }
    if (fade.right_len > 0.0) {
        alpha *= saturate((fade.right - point.x) / fade.right_len);
    }
    if (radii.top_left == 0.0 && radii.top_right == 0.0 && radii.bottom_right == 0.0 && radii.bottom_left == 0.0) {
        return alpha;
    }
    return alpha * saturate(0.5 - quad_sdf(point, bounds, radii));
}

// A blended color with its coverage scaled by `mask`.
fn masked(color: vec4<f32>, mask: f32) -> vec4<f32> {
    let multiplier = select(1.0, mask, globals.premultiplied_alpha != 0u);
    return vec4<f32>(color.rgb * multiplier, color.a * mask);
}


struct GradientColor {
    solid: vec4<f32>,
    color0: vec4<f32>,
    color1: vec4<f32>,
}

// Takes the stops' colors one by one: PowerVR's GLSL compiler refuses what naga writes for an
// array of structs, so shaders never construct or pass one.
fn prepare_gradient_color(tag: u32, color_space: u32,
    solid: Hsla, stop0: Hsla, stop1: Hsla) -> GradientColor {
    var result = GradientColor();

    if (tag == 0u || tag == 2u || tag == 3u || tag == 4u) {
        result.solid = hsla_to_rgba(solid);
    } else if (tag == 1u) {
        // The hsla_to_rgba is returns a linear sRGB color
        result.color0 = hsla_to_rgba(stop0);
        result.color1 = hsla_to_rgba(stop1);

        // Prepare color space in vertex for avoid conversion
        // in fragment shader for performance reasons
        if (color_space == 0u) {
            // sRGB
            result.color0 = linear_to_srgba(result.color0);
            result.color1 = linear_to_srgba(result.color1);
        } else if (color_space == 1u) {
            // Oklab
            result.color0 = linear_srgb_to_oklab(result.color0);
            result.color1 = linear_srgb_to_oklab(result.color1);
        }
    }

    return result;
}

// Where `position` falls between a linear gradient's stops, unclamped. Affine in `position`, so a
// vertex stage can compute it and leave the rest to interpolation.
fn linear_gradient_t(angle: f32, stop0_percentage: f32, stop1_percentage: f32, position: vec2<f32>, bounds: Bounds) -> f32 {
    // -90 degrees to match the CSS gradient angle.
    let radians = (angle % 360.0 - 90.0) * M_PI_F / 180.0;
    var direction = vec2<f32>(cos(radians), sin(radians));

    // Expand the short side to be the same as the long side
    if (bounds.size.x > bounds.size.y) {
        direction.y *= bounds.size.y / bounds.size.x;
    } else {
        direction.x *= bounds.size.x / bounds.size.y;
    }

    // Get the t value for the linear gradient with the color stop percentages.
    let half_size = bounds.size / 2.0;
    let center = bounds.origin + half_size;
    let center_to_point = position - center;
    var t = dot(center_to_point, direction) / length(direction);
    // Check the direct to determine the use x or y
    if (abs(direction.x) > abs(direction.y)) {
        t = (t + half_size.x) / bounds.size.x;
    } else {
        t = (t + half_size.y) / bounds.size.y;
    }

    // Adjust t based on the stop percentages
    return (t - stop0_percentage) / (stop1_percentage - stop0_percentage);
}

fn linear_gradient_at(color_space: u32, t: f32, color0: vec4<f32>, color1: vec4<f32>) -> vec4<f32> {
    let mixed = mix(color0, color1, clamp(t, 0.0, 1.0));
    if (color_space == 1u) {
        return oklab_to_linear_srgb(mixed);
    }
    return srgba_to_linear(mixed);
}

// A solid or patterned background; callers mix a linear gradient (tag 1) from its varyings.
fn gradient_color(tag: u32, gradient_angle_or_pattern_height: f32, position: vec2<f32>, bounds: Bounds,
    solid_color: vec4<f32>) -> vec4<f32> {
    var background_color = vec4<f32>(0.0);

    switch (tag) {
        default: {
            return solid_color;
        }
        case 2u: {
            // pattern slash
            let pattern_width = (gradient_angle_or_pattern_height / 65535.0f) / 255.0f;
            let pattern_interval = (gradient_angle_or_pattern_height % 65535.0f) / 255.0f;
            let pattern_height = pattern_width + pattern_interval;
            let stripe_angle = M_PI_F / 4.0;
            let pattern_period = pattern_height * sin(stripe_angle);
            let rotation = mat2x2<f32>(
                cos(stripe_angle), -sin(stripe_angle),
                sin(stripe_angle), cos(stripe_angle)
            );
            let relative_position = position - bounds.origin;
            let rotated_point = rotation * relative_position;
            let pattern = rotated_point.x % pattern_period;
            let distance = min(pattern, pattern_period - pattern) - pattern_period * (pattern_width / pattern_height) /  2.0f;
            background_color = solid_color;
            background_color.a *= saturate(0.5 - distance);
        }
        case 3u: {
            // checkerboard
            let size = gradient_angle_or_pattern_height;
            let relative_position = position - bounds.origin;

            let x_index = floor(relative_position.x / size);
            let y_index = floor(relative_position.y / size);
            let should_be_colored = (x_index + y_index) % 2.0;

            background_color = solid_color;
            background_color.a *= saturate(should_be_colored);
        }
    }

    return background_color;
}

// --- quads --- //

struct Quad {
    order: u32,
    border_style: u32,
    bounds: Bounds,
    content_mask: Bounds,
    content_radii: Corners,
    content_fade: Fade,
    background: Background,
    border_color: Hsla,
    corner_radii: Corners,
    border_widths: Edges,
}

// Carries everything the fragment stage reads, so it never loads the quad: a load per pixel from
// instance storage is what tiled mobile GPUs are slowest at. Eleven vectors, as many as the
// shadows' stage that PowerVR's GL takes: its limit is not documented.
struct QuadVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) border_color: vec4<f32>,
    // The solid background, or a linear gradient's first stop.
    @location(1) @interpolate(flat) color_a: vec4<f32>,
    // A linear gradient's second stop.
    @location(2) @interpolate(flat) color_b: vec4<f32>,
    // Min and max corners of the area that is all background at full coverage; empty when none.
    @location(3) @interpolate(flat) solid_rect: vec4<f32>,
    @location(4) @interpolate(flat) bounds: vec4<f32>,
    @location(5) @interpolate(flat) content_mask: vec4<f32>,
    // Half floats: the corner radii, then the border widths (top, right, bottom, left).
    @location(6) @interpolate(flat) shape: vec4<u32>,
    // x, y: the mask's corner radii as half floats; z: background tag | color space << 8 |
    // border style << 16; w: the gradient angle or pattern height's bits. Integers, as a flat
    // float may flush such bits to zero.
    @location(7) @interpolate(flat) params: vec4<u32>,
    @location(8) @interpolate(flat) content_fade0: vec4<f32>,
    @location(9) @interpolate(flat) content_fade1: vec4<f32>,
    @location(10) gradient_t: f32,
}

fn bounds_vec(bounds: Bounds) -> vec4<f32> {
    return vec4<f32>(bounds.origin, bounds.size);
}

fn corners_vec(c: Corners) -> vec4<f32> {
    return vec4<f32>(c.top_left, c.top_right, c.bottom_right, c.bottom_left);
}

// Half floats by hand: `pack2x16float` needs a capability some Vulkan drivers lack. For the
// non-negative lengths these carry; anything under 2^-14 is zero.
fn half_bits(v: f32) -> u32 {
    let b = bitcast<u32>(max(v, 0.0));
    let e = i32((b >> 23u) & 0xffu) - 112;
    if (e <= 0) {
        return 0u;
    }
    if (e >= 31) {
        return 0x7bffu;
    }
    let m = b & 0x7fffffu;
    return min(((u32(e) << 10u) | (m >> 13u)) + ((m >> 12u) & 1u), 0x7bffu);
}

fn half_value(h: u32) -> f32 {
    let e = (h >> 10u) & 0x1fu;
    if (e == 0u) {
        return 0.0;
    }
    return bitcast<f32>(((e + 112u) << 23u) | ((h & 0x3ffu) << 13u));
}

fn pack_halves(a: f32, b: f32) -> u32 {
    return half_bits(a) | (half_bits(b) << 16u);
}

fn unpack_halves(packed: u32) -> vec2<f32> {
    return vec2<f32>(half_value(packed & 0xffffu), half_value(packed >> 16u));
}

fn pack_corners(c: Corners) -> vec2<u32> {
    return vec2<u32>(pack_halves(c.top_left, c.top_right), pack_halves(c.bottom_right, c.bottom_left));
}

fn unpack_corners(packed: vec2<u32>) -> Corners {
    let a = unpack_halves(packed.x);
    let b = unpack_halves(packed.y);
    return Corners(a.x, a.y, b.x, b.y);
}

// The varyings of a quad at `unit_vertex`, all but the solid area. Fields, not a `Quad`: that
// holds an array, which PowerVR's GLSL refuses to pass.
// A corner drawn flat never leaves its mask: what a mask hides then costs no fragments.
fn cut_to_mask(position: vec2<f32>, mask: Bounds, slot: u32) -> vec2<f32> {
    return select(position, max(mask.origin, min(position, mask.origin + mask.size)), slot == 0u);
}

fn quad_vertex(unit_vertex: vec2<f32>, bounds: Bounds, mask: Bounds, radii: Corners, borders: Edges,
    mask_radii: Corners, fade: Fade, border_color: Hsla, border_style: u32, tag: u32, color_space: u32,
    angle: f32, solid: Hsla, stop0: LinearColorStop, stop1: LinearColorStop, slot: u32) -> QuadVarying {
    var out = QuadVarying();
    let position = cut_to_mask(unit_vertex * bounds.size + bounds.origin, mask, slot);
    out.position = project_clip(position, slot);
    let gradient = prepare_gradient_color(tag, color_space, solid, stop0.color, stop1.color);
    out.color_a = select(gradient.solid, gradient.color0, tag == 1u);
    out.color_b = gradient.color1;
    out.border_color = hsla_to_rgba(border_color);
    out.bounds = bounds_vec(bounds);
    out.content_mask = bounds_vec(mask);
    out.shape = vec4<u32>(pack_corners(radii),
        pack_halves(borders.top, borders.right), pack_halves(borders.bottom, borders.left));
    out.params = vec4<u32>(pack_corners(mask_radii),
        (tag & 0xffu) | ((color_space & 0xffu) << 8u) | ((border_style & 0xffu) << 16u) | ((slot & 0xffu) << 24u),
        bitcast<u32>(angle));
    out.content_fade0 = vec4<f32>(fade.top, fade.top_len, fade.bottom, fade.bottom_len);
    out.content_fade1 = vec4<f32>(fade.left, fade.left_len, fade.right, fade.right_len);
    if (tag == 1u) {
        out.gradient_t = linear_gradient_t(angle, stop0.percentage, stop1.percentage, position, bounds);
    }
    return out;
}

// The quad as far as the fragment stage reads it; the colors it needs come prepared.
struct QuadFrag {
    // Where the fragment lies on the quad's own (unprojected) plane.
    point: vec2<f32>,
    slot: u32,
    border_style: u32,
    bounds: Bounds,
    content_mask: Bounds,
    content_radii: Corners,
    content_fade: Fade,
    tag: u32,
    color_space: u32,
    gradient_angle_or_pattern_height: f32,
    corner_radii: Corners,
    border_widths: Edges,
}

fn varying_quad(input: QuadVarying) -> QuadFrag {
    var quad: QuadFrag;
    quad.slot = input.params.z >> 24u;
    quad.point = unproject(input.position.xy, quad.slot);
    quad.border_style = (input.params.z >> 16u) & 0xffu;
    quad.bounds = Bounds(input.bounds.xy, input.bounds.zw);
    quad.content_mask = Bounds(input.content_mask.xy, input.content_mask.zw);
    quad.content_radii = unpack_corners(input.params.xy);
    let f0 = input.content_fade0;
    let f1 = input.content_fade1;
    quad.content_fade = Fade(f0.x, f0.y, f0.z, f0.w, f1.x, f1.y, f1.z, f1.w);
    quad.tag = input.params.z & 0xffu;
    quad.color_space = (input.params.z >> 8u) & 0xffu;
    quad.gradient_angle_or_pattern_height = bitcast<f32>(input.params.w);
    quad.corner_radii = unpack_corners(input.shape.xy);
    let tr = unpack_halves(input.shape.z);
    let bl = unpack_halves(input.shape.w);
    quad.border_widths = Edges(tr.x, tr.y, bl.x, bl.y);
    return quad;
}

// Inset 1 - 1/sqrt(2) of a radius, the rect's corner lies on the arc's midpoint, so it is inside
// every corner whatever the border does to the inner radius: the margin covers antialiasing.
fn round_inset(radius: f32) -> f32 {
    return select(0.5, 0.2929 * radius + 1.0, radius > 0.0);
}

fn solid_inset(border: f32, radius0: f32, radius1: f32) -> f32 {
    return select(border + 0.5, 0.0, border == 0.0) + round_inset(max(radius0, radius1));
}

// Where `fs_quad` would return the solid background unmasked, conservatively, so the fragment
// stage can answer those pixels without loading the quad.
fn quad_solid_rect(tag: u32, bounds: Bounds, radii: Corners, borders: Edges,
    mask: Bounds, mask_radii: Corners, fade: Fade) -> vec4<f32> {
    if (tag != 0u) {
        return vec4<f32>(1.0, 1.0, 0.0, 0.0);
    }
    var lo = bounds.origin + vec2<f32>(
        solid_inset(borders.left, radii.top_left, radii.bottom_left),
        solid_inset(borders.top, radii.top_left, radii.top_right));
    var hi = bounds.origin + bounds.size - vec2<f32>(
        solid_inset(borders.right, radii.top_right, radii.bottom_right),
        solid_inset(borders.bottom, radii.bottom_left, radii.bottom_right));
    let mask_radius = max(max(mask_radii.top_left, mask_radii.top_right), max(mask_radii.bottom_right, mask_radii.bottom_left));
    let mask_inset = round_inset(mask_radius) + select(0.0, 0.5, mask_radius > 0.0);
    lo = max(lo, mask.origin + mask_inset);
    hi = min(hi, mask.origin + mask.size - mask_inset);
    if (fade.top_len > 0.0) {
        lo.y = max(lo.y, fade.top + fade.top_len + 0.5);
    }
    if (fade.bottom_len > 0.0) {
        hi.y = min(hi.y, fade.bottom - fade.bottom_len - 0.5);
    }
    if (fade.left_len > 0.0) {
        lo.x = max(lo.x, fade.left + fade.left_len + 0.5);
    }
    if (fade.right_len > 0.0) {
        hi.x = min(hi.x, fade.right - fade.right_len - 0.5);
    }
    return vec4<f32>(lo, hi);
}

@vertex
fn vs_quad(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) instance_id: u32) -> QuadVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    let quad = load_quad(instance_id);
    let bg = quad.background;
    var out = quad_vertex(unit_vertex, quad.bounds, quad.content_mask, quad.corner_radii, quad.border_widths,
        quad.content_radii, quad.content_fade, quad.border_color, quad.border_style, bg.tag, bg.color_space,
        bg.gradient_angle_or_pattern_height, bg.solid, bg.colors[0], bg.colors[1], bg.pad);
    out.solid_rect = quad_solid_rect(bg.tag, quad.bounds, quad.corner_radii,
        quad.border_widths, quad.content_mask, quad.content_radii, quad.content_fade);
    return out;
}

@fragment
fn fs_quad(input: QuadVarying) -> @location(0) vec4<f32> {
    let point = unproject(input.position.xy, input.params.z >> 24u);
    if (all(point > input.solid_rect.xy) && all(point < input.solid_rect.zw)) {
        return blend_color(input.color_a, 1.0);
    }
    let quad = varying_quad(input);
    let mask = mask_alpha(quad.point, quad.content_mask, quad.content_radii, quad.content_fade);
    if (quad.tag == 4u) {
        let cover = saturate(0.5 - quad_sdf(quad.point, quad.bounds, quad.corner_radii));
        return blend_color(input.color_a, sheen_alpha(quad.point, quad.bounds, quad.corner_radii, quad.slot) * cover * mask);
    }
    return masked(quad_color(input, quad), mask);
}

fn quad_color(input: QuadVarying, quad: QuadFrag) -> vec4<f32> {
    // Alpha clip first, since we don't have `clip_distance`.
    if (any(distance_from_clip_rect_impl(quad.point, quad.content_mask) < vec4<f32>(0.0))) {
        return vec4<f32>(0.0);
    }

    var background_color: vec4<f32>;
    if (quad.tag == 1u) {
        background_color = linear_gradient_at(quad.color_space, input.gradient_t,
            input.color_a, input.color_b);
    } else {
        background_color = gradient_color(quad.tag, quad.gradient_angle_or_pattern_height,
            quad.point, quad.bounds, input.color_a);
    }

    let unrounded = quad.corner_radii.top_left == 0.0 &&
        quad.corner_radii.bottom_left == 0.0 &&
        quad.corner_radii.top_right == 0.0 &&
        quad.corner_radii.bottom_right == 0.0;

    // Fast path when the quad is not rounded and doesn't have any border
    if (quad.border_widths.top == 0.0 &&
            quad.border_widths.left == 0.0 &&
            quad.border_widths.right == 0.0 &&
            quad.border_widths.bottom == 0.0 &&
            unrounded) {
        return blend_color(background_color, 1.0);
    }

    let size = quad.bounds.size;
    let half_size = size / 2.0;
    let point = quad.point - quad.bounds.origin;
    let center_to_point = point - half_size;

    // Signed distance field threshold for inclusion of pixels. 0.5 is the
    // minimum distance between the center of the pixel and the edge.
    let antialias_threshold = 0.5;

    // Radius of the nearest corner
    let corner_radius = pick_corner_radius(center_to_point, quad.corner_radii);

    // Width of the nearest borders
    let border = vec2<f32>(
        select(
            quad.border_widths.right,
            quad.border_widths.left,
            center_to_point.x < 0.0),
        select(
            quad.border_widths.bottom,
            quad.border_widths.top,
            center_to_point.y < 0.0));

    // 0-width borders are reduced so that `inner_sdf >= antialias_threshold`.
    // The purpose of this is to not draw antialiasing pixels in this case.
    let reduced_border =
        vec2<f32>(select(border.x, -antialias_threshold, border.x == 0.0),
                  select(border.y, -antialias_threshold, border.y == 0.0));

    // Vector from the corner of the quad bounds to the point, after mirroring
    // the point into the bottom right quadrant. Both components are <= 0.
    let corner_to_point = abs(center_to_point) - half_size;

    // Vector from the point to the center of the rounded corner's circle, also
    // mirrored into bottom right quadrant.
    let corner_center_to_point = corner_to_point + corner_radius;

    // Whether the nearest point on the border is rounded
    let is_near_rounded_corner =
            corner_center_to_point.x >= 0 &&
            corner_center_to_point.y >= 0;

    // Vector from straight border inner corner to point.
    let straight_border_inner_corner_to_point = corner_to_point + reduced_border;

    // Whether the point is beyond the inner edge of the straight border.
    let is_beyond_inner_straight_border =
            straight_border_inner_corner_to_point.x > 0 ||
            straight_border_inner_corner_to_point.y > 0;

    // Whether the point is far enough inside the quad, such that the pixels are
    // not affected by the straight border.
    let is_within_inner_straight_border =
        straight_border_inner_corner_to_point.x < -antialias_threshold &&
        straight_border_inner_corner_to_point.y < -antialias_threshold;

    // Fast path for points that must be part of the background.
    //
    // This could be optimized further for large rounded corners by including
    // points in an inscribed rectangle, or some other quick linear check.
    // However, that might negatively impact performance in the case of
    // reasonable sizes for rounded corners.
    if (is_within_inner_straight_border && !is_near_rounded_corner) {
        return blend_color(background_color, 1.0);
    }

    // Signed distance of the point to the outside edge of the quad's border. It
    // is positive outside this edge, and negative inside.
    let outer_sdf = quad_sdf_impl(corner_center_to_point, corner_radius);

    // Approximate signed distance of the point to the inside edge of the quad's
    // border. It is negative outside this edge (within the border), and
    // positive inside.
    //
    // This is not always an accurate signed distance:
    // * The rounded portions with varying border width use an approximation of
    //   nearest-point-on-ellipse.
    // * When it is quickly known to be outside the edge, -1.0 is used.
    var inner_sdf = 0.0;
    if (corner_center_to_point.x <= 0 || corner_center_to_point.y <= 0) {
        // Fast paths for straight borders.
        inner_sdf = -max(straight_border_inner_corner_to_point.x,
                         straight_border_inner_corner_to_point.y);
    } else if (is_beyond_inner_straight_border) {
        // Fast path for points that must be outside the inner edge.
        inner_sdf = -1.0;
    } else if (reduced_border.x == reduced_border.y) {
        // Fast path for circular inner edge.
        inner_sdf = -(outer_sdf + reduced_border.x);
    } else {
        let ellipse_radii = max(vec2<f32>(0.0), corner_radius - reduced_border);
        inner_sdf = quarter_ellipse_sdf(corner_center_to_point, ellipse_radii);
    }

    // Negative when inside the border
    let border_sdf = max(inner_sdf, outer_sdf);

    var color = background_color;
    if (border_sdf < antialias_threshold) {
        var border_color = input.border_color;

        // Dashed border logic when border_style == 1
        if (quad.border_style == 1) {
            // Position along the perimeter in "dash space", where each dash
            // period has length 1
            var t = 0.0;

            // Total number of dash periods, so that the dash spacing can be
            // adjusted to evenly divide it
            var max_t = 0.0;

            // Border width is proportional to dash size. This is the behavior
            // used by browsers, but also avoids dashes from different segments
            // overlapping when dash size is smaller than the border width.
            //
            // Dash pattern: (2 * border width) dash, (1 * border width) gap
            let dash_length_per_width = 2.0;
            let dash_gap_per_width = 1.0;
            let dash_period_per_width = dash_length_per_width + dash_gap_per_width;

            // Since the dash size is determined by border width, the density of
            // dashes varies. Multiplying a pixel distance by this returns a
            // position in dash space - it has units (dash period / pixels). So
            // a dash velocity of (1 / 10) is 1 dash every 10 pixels.
            var dash_velocity = 0.0;

            // Dividing this by the border width gives the dash velocity
            let dv_numerator = 1.0 / dash_period_per_width;

            if (unrounded) {
                // When corners aren't rounded, the dashes are separately laid
                // out on each straight line, rather than around the whole
                // perimeter. This way each line starts and ends with a dash.
                let is_horizontal =
                        corner_center_to_point.x <
                        corner_center_to_point.y;

                // When applying dashed borders to just some, not all, the sides.
                // The way we chose border widths above sometimes comes with a 0 width value.
                // So we choose again to avoid division by zero.
                // TODO: A better solution exists taking a look at the whole file.
                // this does not fix single dashed borders at the corners
                let dashed_border = vec2<f32>(
                        max(
                            quad.border_widths.bottom,
                            quad.border_widths.top,
                        ),
                        max(
                            quad.border_widths.right,
                            quad.border_widths.left,
                        )
                   );

                let border_width = select(dashed_border.y, dashed_border.x, is_horizontal);
                dash_velocity = dv_numerator / border_width;
                t = select(point.y, point.x, is_horizontal) * dash_velocity;
                max_t = select(size.y, size.x, is_horizontal) * dash_velocity;
            } else {
                // When corners are rounded, the dashes are laid out clockwise
                // around the whole perimeter.

                let r_tr = quad.corner_radii.top_right;
                let r_br = quad.corner_radii.bottom_right;
                let r_bl = quad.corner_radii.bottom_left;
                let r_tl = quad.corner_radii.top_left;

                let w_t = quad.border_widths.top;
                let w_r = quad.border_widths.right;
                let w_b = quad.border_widths.bottom;
                let w_l = quad.border_widths.left;

                // Straight side dash velocities
                let dv_t = select(dv_numerator / w_t, 0.0, w_t <= 0.0);
                let dv_r = select(dv_numerator / w_r, 0.0, w_r <= 0.0);
                let dv_b = select(dv_numerator / w_b, 0.0, w_b <= 0.0);
                let dv_l = select(dv_numerator / w_l, 0.0, w_l <= 0.0);

                // Straight side lengths in dash space
                let s_t = (size.x - r_tl - r_tr) * dv_t;
                let s_r = (size.y - r_tr - r_br) * dv_r;
                let s_b = (size.x - r_br - r_bl) * dv_b;
                let s_l = (size.y - r_bl - r_tl) * dv_l;

                let corner_dash_velocity_tr = corner_dash_velocity(dv_t, dv_r);
                let corner_dash_velocity_br = corner_dash_velocity(dv_b, dv_r);
                let corner_dash_velocity_bl = corner_dash_velocity(dv_b, dv_l);
                let corner_dash_velocity_tl = corner_dash_velocity(dv_t, dv_l);

                // Corner lengths in dash space
                let c_tr = r_tr * (M_PI_F / 2.0) * corner_dash_velocity_tr;
                let c_br = r_br * (M_PI_F / 2.0) * corner_dash_velocity_br;
                let c_bl = r_bl * (M_PI_F / 2.0) * corner_dash_velocity_bl;
                let c_tl = r_tl * (M_PI_F / 2.0) * corner_dash_velocity_tl;

                // Cumulative dash space upto each segment
                let upto_tr = s_t;
                let upto_r = upto_tr + c_tr;
                let upto_br = upto_r + s_r;
                let upto_b = upto_br + c_br;
                let upto_bl = upto_b + s_b;
                let upto_l = upto_bl + c_bl;
                let upto_tl = upto_l + s_l;
                max_t = upto_tl + c_tl;

                if (is_near_rounded_corner) {
                    let radians = atan2(corner_center_to_point.y,
                                        corner_center_to_point.x);
                    let corner_t = radians * corner_radius;

                    if (center_to_point.x >= 0.0) {
                        if (center_to_point.y < 0.0) {
                            dash_velocity = corner_dash_velocity_tr;
                            // Subtracted because radians is pi/2 to 0 when
                            // going clockwise around the top right corner,
                            // since the y axis has been flipped
                            t = upto_r - corner_t * dash_velocity;
                        } else {
                            dash_velocity = corner_dash_velocity_br;
                            // Added because radians is 0 to pi/2 when going
                            // clockwise around the bottom-right corner
                            t = upto_br + corner_t * dash_velocity;
                        }
                    } else {
                        if (center_to_point.y >= 0.0) {
                            dash_velocity = corner_dash_velocity_bl;
                            // Subtracted because radians is pi/2 to 0 when
                            // going clockwise around the bottom-left corner,
                            // since the x axis has been flipped
                            t = upto_l - corner_t * dash_velocity;
                        } else {
                            dash_velocity = corner_dash_velocity_tl;
                            // Added because radians is 0 to pi/2 when going
                            // clockwise around the top-left corner, since both
                            // axis were flipped
                            t = upto_tl + corner_t * dash_velocity;
                        }
                    }
                } else {
                    // Straight borders
                    let is_horizontal =
                            corner_center_to_point.x <
                            corner_center_to_point.y;
                    if (is_horizontal) {
                        if (center_to_point.y < 0.0) {
                            dash_velocity = dv_t;
                            t = (point.x - r_tl) * dash_velocity;
                        } else {
                            dash_velocity = dv_b;
                            t = upto_bl - (point.x - r_bl) * dash_velocity;
                        }
                    } else {
                        if (center_to_point.x < 0.0) {
                            dash_velocity = dv_l;
                            t = upto_tl - (point.y - r_tl) * dash_velocity;
                        } else {
                            dash_velocity = dv_r;
                            t = upto_r + (point.y - r_tr) * dash_velocity;
                        }
                    }
                }
            }

            let dash_length = dash_length_per_width / dash_period_per_width;
            let desired_dash_gap = dash_gap_per_width / dash_period_per_width;

            // Straight borders should start and end with a dash, so max_t is
            // reduced to cause this.
            max_t -= select(0.0, dash_length, unrounded);
            if (max_t >= 1.0) {
                // Adjust dash gap to evenly divide max_t.
                let dash_count = floor(max_t);
                let dash_period = max_t / dash_count;
                border_color.a *= dash_alpha(
                    t,
                    dash_period,
                    dash_length,
                    dash_velocity,
                    antialias_threshold);
            } else if (unrounded) {
                // When there isn't enough space for the full gap between the
                // two start / end dashes of a straight border, reduce gap to
                // make them fit.
                let dash_gap = max_t - dash_length;
                if (dash_gap > 0.0) {
                    let dash_period = dash_length + dash_gap;
                    border_color.a *= dash_alpha(
                        t,
                        dash_period,
                        dash_length,
                        dash_velocity,
                        antialias_threshold);
                }
            }
        }

        // Blend the border on top of the background and then linearly interpolate
        // between the two as we slide inside the background.
        let blended_border = over(background_color, border_color);
        color = mix(background_color, blended_border,
                    saturate(antialias_threshold - inner_sdf));
    }

    return blend_color(color, saturate(antialias_threshold - outer_sdf));
}

// Returns the dash velocity of a corner given the dash velocity of the two
// sides, by returning the slower velocity (larger dashes).
//
// Since 0 is used for dash velocity when the border width is 0 (instead of
// +inf), this returns the other dash velocity in that case.
//
// An alternative to this might be to appropriately interpolate the dash
// velocity around the corner, but that seems overcomplicated.
fn corner_dash_velocity(dv1: f32, dv2: f32) -> f32 {
    if (dv1 == 0.0) {
        return dv2;
    } else if (dv2 == 0.0) {
        return dv1;
    } else {
        return min(dv1, dv2);
    }
}

// Returns alpha used to render antialiased dashes.
// `t` is within the dash when `fmod(t, period) < length`.
fn dash_alpha(t: f32, period: f32, length: f32, dash_velocity: f32, antialias_threshold: f32) -> f32 {
    let half_period = period / 2;
    let half_length = length / 2;
    // Value in [-half_period, half_period].
    // The dash is in [-half_length, half_length].
    let centered = fmod(t + half_period - half_length, period) - half_period;
    // Signed distance for the dash, negative values are inside the dash.
    let signed_distance = abs(centered) - half_length;
    // Antialiased alpha based on the signed distance.
    return saturate(antialias_threshold - signed_distance / dash_velocity);
}

// This approximates distance to the nearest point to a quarter ellipse in a way
// that is sufficient for anti-aliasing when the ellipse is not very eccentric.
// The components of `point` are expected to be positive.
//
// Negative on the outside and positive on the inside.
fn quarter_ellipse_sdf(point: vec2<f32>, radii: vec2<f32>) -> f32 {
    // Scale the space to treat the ellipse like a unit circle.
    let circle_vec = point / radii;
    let unit_circle_sdf = length(circle_vec) - 1.0;
    // Approximate up-scaling of the length by using the average of the radii.
    //
    // TODO: A better solution would be to use the gradient of the implicit
    // function for an ellipse to approximate a scaling factor.
    return unit_circle_sdf * (radii.x + radii.y) * -0.5;
}

// Modulus that has the same sign as `a`.
fn fmod(a: f32, b: f32) -> f32 {
    return a - b * trunc(a / b);
}

// --- shadows --- //

struct Shadow {
    order: u32,
    blur_radius: f32,
    // The shadow rect for drop shadows; the "hole" rect for inset shadows.
    bounds: Bounds,
    corner_radii: Corners,
    content_mask: Bounds,
    content_radii: Corners,
    content_fade: Fade,
    color: Hsla,
    // Only consulted when `inset == 1u`: the element's own bounds, used as a rounded-rect
    // clip so the shadow never escapes the element.
    element_bounds: Bounds,
    element_corner_radii: Corners,
    // 0 = drop shadow, 1 = inset shadow.
    inset: u32,
    pad: u32, // align to 8 bytes
}

// Like `QuadVarying`, everything the fragment stage reads.
struct ShadowVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) color: vec4<f32>,
    @location(1) @interpolate(flat) bounds: vec4<f32>,
    @location(2) @interpolate(flat) corner_radii: vec4<f32>,
    @location(3) @interpolate(flat) content_mask: vec4<f32>,
    @location(4) @interpolate(flat) content_radii: vec4<f32>,
    @location(5) @interpolate(flat) content_fade0: vec4<f32>,
    @location(6) @interpolate(flat) content_fade1: vec4<f32>,
    @location(7) @interpolate(flat) element_bounds: vec4<f32>,
    @location(8) @interpolate(flat) element_radii: vec4<f32>,
    @location(9) @interpolate(flat) blur_radius: f32,
    @location(10) @interpolate(flat) inset: u32,
}

fn varying_shadow(input: ShadowVarying) -> Shadow {
    var shadow = Shadow();
    shadow.blur_radius = input.blur_radius;
    shadow.bounds = Bounds(input.bounds.xy, input.bounds.zw);
    let c = input.corner_radii;
    shadow.corner_radii = Corners(c.x, c.y, c.z, c.w);
    shadow.content_mask = Bounds(input.content_mask.xy, input.content_mask.zw);
    let r = input.content_radii;
    shadow.content_radii = Corners(r.x, r.y, r.z, r.w);
    let f0 = input.content_fade0;
    let f1 = input.content_fade1;
    shadow.content_fade = Fade(f0.x, f0.y, f0.z, f0.w, f1.x, f1.y, f1.z, f1.w);
    shadow.element_bounds = Bounds(input.element_bounds.xy, input.element_bounds.zw);
    let e = input.element_radii;
    shadow.element_corner_radii = Corners(e.x, e.y, e.z, e.w);
    shadow.inset = input.inset;
    return shadow;
}

@vertex
fn vs_shadow(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) instance_id: u32) -> ShadowVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    var shadow = load_shadow(instance_id);

    var geometry: Bounds;
    if (shadow.inset == 1u) {
        geometry = shadow.element_bounds;
    } else {
        // Leave room for the gaussian tail outside the shadow rect.
        let margin = 3.0 * shadow.blur_radius;
        geometry = shadow.bounds;
        geometry.origin -= vec2<f32>(margin);
        geometry.size += 2.0 * vec2<f32>(margin);
    }

    var out = ShadowVarying();
    let corner = unit_vertex * geometry.size + geometry.origin;
    out.position = to_device_position_impl(cut_to_mask(corner, shadow.content_mask, 0u));
    out.color = hsla_to_rgba(shadow.color);
    out.bounds = bounds_vec(shadow.bounds);
    out.corner_radii = corners_vec(shadow.corner_radii);
    out.content_mask = bounds_vec(shadow.content_mask);
    out.content_radii = corners_vec(shadow.content_radii);
    let fade = shadow.content_fade;
    out.content_fade0 = vec4<f32>(fade.top, fade.top_len, fade.bottom, fade.bottom_len);
    out.content_fade1 = vec4<f32>(fade.left, fade.left_len, fade.right, fade.right_len);
    out.element_bounds = bounds_vec(shadow.element_bounds);
    out.element_radii = corners_vec(shadow.element_corner_radii);
    out.blur_radius = shadow.blur_radius;
    out.inset = shadow.inset;
    return out;
}

@fragment
fn fs_shadow(input: ShadowVarying) -> @location(0) vec4<f32> {
    let shadow = varying_shadow(input);
    // Alpha clip first, since we don't have `clip_distance`.
    if (any(distance_from_clip_rect_impl(input.position.xy, shadow.content_mask) < vec4<f32>(0.0))) {
        return vec4<f32>(0.0);
    }

    var element_distance = 0.0;
    if (shadow.inset != 0u) {
        element_distance = quad_sdf(input.position.xy, shadow.element_bounds, shadow.element_corner_radii);
        // Under the element, a shadow drawn outside it only covers nothing.
        if (shadow.inset == 2u && element_distance <= -0.5) {
            return blend_color(input.color, 0.0);
        }
    }

    let half_size = shadow.bounds.size / 2.0;
    let center = shadow.bounds.origin + half_size;
    let center_to_point = input.position.xy - center;

    let corner_radius = pick_corner_radius(center_to_point, shadow.corner_radii);

    // Three blur radii in from every edge and corner, the shadow is all but solid (alpha within
    // 0.3% of 1, under an 8-bit step at shadow opacities): skip the samples.
    let max_radius = max(max(shadow.corner_radii.top_left, shadow.corner_radii.top_right),
        max(shadow.corner_radii.bottom_right, shadow.corner_radii.bottom_left));
    let clear = abs(center_to_point) < half_size - (3.0 * shadow.blur_radius + max_radius);

    var alpha: f32;
    if (all(clear)) {
        alpha = 1.0;
    } else if (shadow.blur_radius == 0.0) {
        let distance = quad_sdf(input.position.xy, shadow.bounds, shadow.corner_radii);
        alpha = saturate(0.5 - distance);
    } else if (any(clear)) {
        // As far from every corner in one axis, the rounding can't reach: a sharp rect's blur,
        // which separates into one erf pair per axis.
        let scale = sqrt(0.5) / shadow.blur_radius;
        let edges = 0.5 * (erf((center_to_point + half_size) * scale) - erf((center_to_point - half_size) * scale));
        alpha = edges.x * edges.y;
    } else {
        // The signal is only non-zero in a limited range, so don't waste samples
        let low = center_to_point.y - half_size.y;
        let high = center_to_point.y + half_size.y;
        let start = clamp(-3.0 * shadow.blur_radius, low, high);
        let end = clamp(3.0 * shadow.blur_radius, low, high);

        // Accumulate samples (we can get away with surprisingly few samples)
        let step = (end - start) / 4.0;
        var y = start + step * 0.5;
        alpha = 0.0;
        for (var i = 0; i < 4; i += 1) {
            let blur = blur_along_x(center_to_point.x, center_to_point.y - y,
                shadow.blur_radius, corner_radius, half_size);
            alpha +=  blur * gaussian(y, shadow.blur_radius) * step;
            y += step;
        }
    }

    if (shadow.inset == 1u) {
        // The inset shadow is the complement of the (blurred) hole rect, clipped to the element.
        // `saturate(0.5 - d)` gives a 1-pixel antialiased edge: d <= -0.5 -> 1, d >= 0.5 -> 0.
        alpha = 1.0 - alpha;
        alpha *= saturate(0.5 - element_distance);
    } else if (shadow.inset == 2u) {
        // A box's own shadow, as CSS draws it: outside its border box only.
        alpha *= saturate(0.5 + element_distance);
    }

    alpha *= mask_alpha(input.position.xy, shadow.content_mask, shadow.content_radii, shadow.content_fade);
    return blend_color(input.color, alpha);
}

// --- path rasterization --- //

// A multiple of 16 bytes: GL and WebGL refuse storage arrays of any other stride.
struct PathRasterizationVertex {
    xy_position: vec2<f32>,
    st_position: vec2<f32>,
    color: Background,
    bounds: Bounds,
    pad0: u32,
    pad1: u32,
}



// As `QuadVarying`, everything the fragment stage reads. A path's vertices share its color and
// bounds, so flat values are the same whichever vertex provokes.
struct PathRasterizationVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) st_position: vec2<f32>,
    @location(1) @interpolate(flat) solid: vec4<f32>,
    @location(2) @interpolate(flat) color0: vec4<f32>,
    @location(3) @interpolate(flat) color1: vec4<f32>,
    @location(4) @interpolate(flat) bounds: vec4<f32>,
    // As `QuadVarying::params`, without a border style.
    @location(5) @interpolate(flat) params: vec4<u32>,
    @location(6) gradient_t: f32,
}

@vertex
fn vs_path_rasterization(@builtin(vertex_index) vertex_id: u32) -> PathRasterizationVarying {
    let v = load_path_vertex(vertex_id);
    let background = v.color;

    var out = PathRasterizationVarying();
    out.position = to_device_position_impl(v.xy_position);
    out.st_position = v.st_position;
    let prepared = prepare_gradient_color(background.tag, background.color_space, background.solid,
        background.colors[0].color, background.colors[1].color);
    out.solid = prepared.solid;
    out.color0 = prepared.color0;
    out.color1 = prepared.color1;
    out.bounds = bounds_vec(v.bounds);
    out.params = vec4<u32>((background.tag & 0xffu) | ((background.color_space & 0xffu) << 8u),
        bitcast<u32>(background.gradient_angle_or_pattern_height), 0u, 0u);
    if (background.tag == 1u) {
        out.gradient_t = linear_gradient_t(background.gradient_angle_or_pattern_height,
            background.colors[0].percentage, background.colors[1].percentage, v.xy_position, v.bounds);
    }
    return out;
}

@fragment
fn fs_path_rasterization(input: PathRasterizationVarying) -> @location(0) vec4<f32> {
    return path_color(input, input.position.xy + path_origin());
}

// A feathered path, straight into the frame.
@fragment
fn fs_feathered_path(input: PathRasterizationVarying) -> @location(0) vec4<f32> {
    return path_color(input, input.position.xy);
}

fn path_color(input: PathRasterizationVarying, position: vec2<f32>) -> vec4<f32> {
    let dx = dpdx(input.st_position);
    let dy = dpdy(input.st_position);
    let bounds = Bounds(input.bounds.xy, input.bounds.zw);
    if (any(distance_from_clip_rect_impl(position, bounds) < vec4<f32>(0.0))) {
        return vec4<f32>(0.0);
    }

    var alpha: f32;
    if (length(vec2<f32>(dx.x, dy.x)) < 0.001) {
        // If the gradient is too small, return a solid color.
        alpha = 1.0;
    } else {
        let gradient = 2.0 * input.st_position.xx * vec2<f32>(dx.x, dy.x) - vec2<f32>(dx.y, dy.y);
        let f = input.st_position.x * input.st_position.x - input.st_position.y;
        let distance = f / length(gradient);
        alpha = saturate(0.5 - distance);
    }
    let tag = input.params.x & 0xffu;
    var color: vec4<f32>;
    if (tag == 1u) {
        color = linear_gradient_at((input.params.x >> 8u) & 0xffu, input.gradient_t, input.color0, input.color1);
    } else {
        color = gradient_color(tag, bitcast<f32>(input.params.y), position, bounds, input.solid);
    }
    return vec4<f32>(color.rgb * color.a * alpha, color.a * alpha);
}

// --- paths --- //

// Where the path texture's corner sits on screen, in device pixels: `globals.pad` as x | y << 16.
fn path_origin() -> vec2<f32> {
    return vec2<f32>(f32(globals.pad & 0xffffu), f32(globals.pad >> 16u));
}

struct PathSprite {
    bounds: Bounds,
}


struct PathVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) texture_coords: vec2<f32>,
}

@vertex
fn vs_path(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) instance_id: u32) -> PathVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    let sprite = load_path_sprite(instance_id);
    // Don't apply content mask because it was already accounted for when rasterizing the path.
    let device_position = to_device_position(unit_vertex, sprite.bounds);
    // The intermediate texture covers the paths' reach, its corner at `path_origin`.
    let screen_position = sprite.bounds.origin + unit_vertex * sprite.bounds.size;
    let texture_coords = (screen_position - path_origin()) / vec2<f32>(textureDimensions(t_sprite));

    var out = PathVarying();
    out.position = device_position;
    out.texture_coords = texture_coords;

    return out;
}

@fragment
fn fs_path(input: PathVarying) -> @location(0) vec4<f32> {
    let sample = textureSample(t_sprite, s_sprite, input.texture_coords);
    return sample;
}

// --- underlines --- //

struct Underline {
    order: u32,
    pad: u32,
    bounds: Bounds,
    content_mask: Bounds,
    content_radii: Corners,
    content_fade: Fade,
    color: Hsla,
    thickness: f32,
    wavy: u32,
}


struct UnderlineVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) color: vec4<f32>,
    @location(1) @interpolate(flat) underline_id: u32,
    //TODO: use `clip_distance` once Naga supports it
    @location(3) clip_distances: vec4<f32>,
}

@vertex
fn vs_underline(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) instance_id: u32) -> UnderlineVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    let underline = load_underline(instance_id);

    var out = UnderlineVarying();
    out.position = to_device_position(unit_vertex, underline.bounds);
    out.color = hsla_to_rgba(underline.color);
    out.underline_id = instance_id;
    out.clip_distances = distance_from_clip_rect(unit_vertex, underline.bounds, underline.content_mask);
    return out;
}

@fragment
fn fs_underline(input: UnderlineVarying) -> @location(0) vec4<f32> {
    const WAVE_FREQUENCY: f32 = 2.0;
    const WAVE_HEIGHT_RATIO: f32 = 0.8;

    // Alpha clip first, since we don't have `clip_distance`.
    if (any(input.clip_distances < vec4<f32>(0.0))) {
        return vec4<f32>(0.0);
    }

    let underline = load_underline(input.underline_id);
    let mask = mask_alpha(input.position.xy, underline.content_mask, underline.content_radii, underline.content_fade);
    if (underline.wavy == 0u)
    {
        return blend_color(input.color, input.color.a * mask);
    }

    let half_thickness = underline.thickness * 0.5;

    let st = (input.position.xy - underline.bounds.origin) / underline.bounds.size.y - vec2<f32>(0.0, 0.5);
    let frequency = M_PI_F * WAVE_FREQUENCY * underline.thickness / underline.bounds.size.y;
    let amplitude = (underline.thickness * WAVE_HEIGHT_RATIO) / underline.bounds.size.y;

    let sine = sin(st.x * frequency) * amplitude;
    let dSine = cos(st.x * frequency) * amplitude * frequency;
    let distance = (st.y - sine) / sqrt(1.0 + dSine * dSine);
    let distance_in_pixels = distance * underline.bounds.size.y;
    let distance_from_top_border = distance_in_pixels - half_thickness;
    let distance_from_bottom_border = distance_in_pixels + half_thickness;
    let alpha = saturate(0.5 - max(-distance_from_bottom_border, distance_from_top_border));
    return blend_color(input.color, alpha * input.color.a * mask);
}

// --- monochrome sprites --- //

struct MonochromeSprite {
    order: u32,
    pad: u32,
    tile: AtlasTile,
    bounds: Bounds,
    content_mask: Bounds,
    content_radii: Corners,
    content_fade: Fade,
    color: Hsla,
    transformation: TransformationMatrix,
}


struct MonoSpriteVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) tile_position: vec2<f32>,
    @location(1) @interpolate(flat) color: vec4<f32>,
    // The contrast and brightness the gamma correction takes: per sprite, not per pixel.
    @location(2) @interpolate(flat) correction: vec2<f32>,
    @location(3) clip_distances: vec4<f32>,
    @location(4) @interpolate(flat) mask_bounds: vec4<f32>,
    @location(5) @interpolate(flat) mask_radii: vec4<f32>,
    @location(6) @interpolate(flat) mask_fade: vec4<f32>,
    @location(7) @interpolate(flat) mask_fade_x: vec4<f32>,
    @location(8) @interpolate(flat) slot: u32,
}

@vertex
fn vs_mono_sprite(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) instance_id: u32) -> MonoSpriteVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    let sprite = load_mono_sprite(instance_id);

    var out = MonoSpriteVarying();
    let flat_position = transpose(sprite.transformation.rotation_scale) * (unit_vertex * sprite.bounds.size + sprite.bounds.origin)
        + sprite.transformation.translation;
    out.position = project_clip(flat_position, sprite.pad);
    out.slot = sprite.pad;

    out.tile_position = to_tile_position(unit_vertex, sprite.tile);
    out.color = hsla_to_rgba(sprite.color);
    out.correction = glyph_correction(out.color.rgb, sprite.tile.padding);
    out.clip_distances = distance_from_clip_rect_transformed(unit_vertex, sprite.bounds, sprite.content_mask, sprite.transformation);
    out.mask_bounds = vec4<f32>(sprite.content_mask.origin, sprite.content_mask.size);
    out.mask_radii = vec4<f32>(sprite.content_radii.top_left, sprite.content_radii.top_right, sprite.content_radii.bottom_right, sprite.content_radii.bottom_left);
    out.mask_fade = vec4<f32>(sprite.content_fade.top, sprite.content_fade.top_len, sprite.content_fade.bottom, sprite.content_fade.bottom_len);
    out.mask_fade_x = vec4<f32>(sprite.content_fade.left, sprite.content_fade.left_len, sprite.content_fade.right, sprite.content_fade.right_len);
    return out;
}

// `mask_alpha` over a mask carried in flat varyings.
fn varying_mask_alpha(point: vec2<f32>, bounds: vec4<f32>, radii: vec4<f32>, fade: vec4<f32>, fade_x: vec4<f32>) -> f32 {
    return mask_alpha(
        point,
        Bounds(bounds.xy, bounds.zw),
        Corners(radii.x, radii.y, radii.z, radii.w),
        Fade(fade.x, fade.y, fade.z, fade.w, fade_x.x, fade_x.y, fade_x.z, fade_x.w),
    );
}

@fragment
fn fs_mono_sprite(input: MonoSpriteVarying) -> @location(0) vec4<f32> {
    let sample = textureSample(t_sprite, s_sprite, input.tile_position).r;
    let alpha_corrected = glyph_alpha(sample, input.correction);

    // Alpha clip after using the derivatives.
    if (any(input.clip_distances < vec4<f32>(0.0))) {
        return vec4<f32>(0.0);
    }

    return blend_color(input.color, alpha_corrected * varying_mask_alpha(unproject(input.position.xy, input.slot), input.mask_bounds, input.mask_radii, input.mask_fade, input.mask_fade_x));
}

// --- polychrome sprites --- //

struct PolychromeSprite {
    order: u32,
    hole: u32,
    tile: AtlasTile,
    grayscale: u32,
    opacity: f32,
    bounds: Bounds,
    content_mask: Bounds,
    content_radii: Corners,
    content_fade: Fade,
    corner_radii: Corners,
}


// As `QuadVarying`, everything the fragment stage reads.
struct PolySpriteVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) tile_position: vec2<f32>,
    // As `QuadVarying::solid_rect`: where neither rounding nor the mask touches the image.
    @location(1) @interpolate(flat) solid_rect: vec4<f32>,
    @location(2) @interpolate(flat) bounds: vec4<f32>,
    @location(3) @interpolate(flat) corner_radii: vec4<f32>,
    @location(4) @interpolate(flat) mask_bounds: vec4<f32>,
    @location(5) @interpolate(flat) mask_radii: vec4<f32>,
    @location(6) @interpolate(flat) mask_fade: vec4<f32>,
    @location(7) @interpolate(flat) mask_fade_x: vec4<f32>,
    @location(8) @interpolate(flat) opacity: f32,
    @location(9) @interpolate(flat) grayscale: u32,
}

@vertex
fn vs_poly_sprite(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) instance_id: u32) -> PolySpriteVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    let sprite = load_poly_sprite(instance_id);

    var out = PolySpriteVarying();
    let slot = sprite.grayscale >> 8u;
    let corner = unit_vertex * sprite.bounds.size + sprite.bounds.origin;
    let position = cut_to_mask(corner, sprite.content_mask, slot);
    out.position = project_clip(position, slot);
    out.tile_position = to_tile_position(unit_vertex + (position - corner) / sprite.bounds.size, sprite.tile);
    out.solid_rect = quad_solid_rect(0u, sprite.bounds, sprite.corner_radii, Edges(0.0, 0.0, 0.0, 0.0),
        sprite.content_mask, sprite.content_radii, sprite.content_fade);
    out.bounds = bounds_vec(sprite.bounds);
    out.corner_radii = corners_vec(sprite.corner_radii);
    out.mask_bounds = bounds_vec(sprite.content_mask);
    out.mask_radii = corners_vec(sprite.content_radii);
    let fade = sprite.content_fade;
    out.mask_fade = vec4<f32>(fade.top, fade.top_len, fade.bottom, fade.bottom_len);
    out.mask_fade_x = vec4<f32>(fade.left, fade.left_len, fade.right, fade.right_len);
    out.opacity = sprite.opacity;
    out.grayscale = sprite.grayscale;
    return out;
}

// Where the four texels the filter mixes are not all opaque, they are mixed premultiplied, as a
// browser or a compositor does: a clear texel's colour must not bleed a dark fringe into the
// edge. Opaque texels, and clear ones, mix the same either way and keep the sampler's own result.
fn premultiplied_filter(sample: vec4<f32>, uv: vec2<f32>) -> vec4<f32> {
    if (sample.a >= 1.0 || sample.a <= 0.0) {
        return sample;
    }
    let size = vec2<f32>(textureDimensions(t_sprite, 0));
    let p = uv * size - 0.5;
    let f = fract(p);
    let i0 = vec2<i32>(floor(p));
    let hi = vec2<i32>(size) - vec2<i32>(1);
    let a = clamp(i0, vec2<i32>(0), hi);
    let b = clamp(i0 + vec2<i32>(1), vec2<i32>(0), hi);
    let t00 = textureLoad(t_sprite, vec2<i32>(a.x, a.y), 0);
    let t10 = textureLoad(t_sprite, vec2<i32>(b.x, a.y), 0);
    let t01 = textureLoad(t_sprite, vec2<i32>(a.x, b.y), 0);
    let t11 = textureLoad(t_sprite, vec2<i32>(b.x, b.y), 0);
    let p00 = vec4<f32>(t00.rgb * t00.a, t00.a);
    let p10 = vec4<f32>(t10.rgb * t10.a, t10.a);
    let p01 = vec4<f32>(t01.rgb * t01.a, t01.a);
    let p11 = vec4<f32>(t11.rgb * t11.a, t11.a);
    let mixed = mix(mix(p00, p10, f.x), mix(p01, p11, f.x), f.y);
    if (mixed.a <= 0.0) {
        return vec4<f32>(0.0);
    }
    return vec4<f32>(mixed.rgb / mixed.a, mixed.a);
}

@fragment
fn fs_poly_sprite(input: PolySpriteVarying) -> @location(0) vec4<f32> {
    let sample = premultiplied_filter(textureSample(t_sprite, s_sprite, input.tile_position), input.tile_position);
    let point = unproject(input.position.xy, input.grayscale >> 8u);
    if (all(point > input.solid_rect.xy) && all(point < input.solid_rect.zw)) {
        var color = sample;
        if ((input.grayscale & 1u) != 0u) {
            color = vec4<f32>(vec3<f32>(dot(color.rgb, GRAYSCALE_FACTORS)), sample.a);
        }
        return blend_color(color, input.opacity);
    }
    // Alpha clip after using the derivatives.
    let mask_bounds = Bounds(input.mask_bounds.xy, input.mask_bounds.zw);
    if (any(distance_from_clip_rect_impl(point, mask_bounds) < vec4<f32>(0.0))) {
        return vec4<f32>(0.0);
    }

    let r = input.corner_radii;
    let distance = quad_sdf(point, Bounds(input.bounds.xy, input.bounds.zw), Corners(r.x, r.y, r.z, r.w));

    var color = sample;
    if ((input.grayscale & 1u) != 0u) {
        let grayscale = dot(color.rgb, GRAYSCALE_FACTORS);
        color = vec4<f32>(vec3<f32>(grayscale), sample.a);
    }
    let mask = varying_mask_alpha(point, input.mask_bounds, input.mask_radii, input.mask_fade, input.mask_fade_x);
    return blend_color(color, input.opacity * saturate(0.5 - distance) * mask);
}

// A picture's coverage taken out of what is drawn under it, color and alpha alike (the hole
// pipeline blends by one minus source alpha): the compositor's picture below shows through it.
@fragment
fn fs_poly_hole(input: PolySpriteVarying) -> @location(0) vec4<f32> {
    let point = unproject(input.position.xy, input.grayscale >> 8u);
    if (all(point > input.solid_rect.xy) && all(point < input.solid_rect.zw)) {
        return vec4<f32>(0.0, 0.0, 0.0, input.opacity);
    }
    let mask_bounds = Bounds(input.mask_bounds.xy, input.mask_bounds.zw);
    if (any(distance_from_clip_rect_impl(point, mask_bounds) < vec4<f32>(0.0))) {
        return vec4<f32>(0.0);
    }
    let r = input.corner_radii;
    let distance = quad_sdf(point, Bounds(input.bounds.xy, input.bounds.zw), Corners(r.x, r.y, r.z, r.w));
    let mask = varying_mask_alpha(point, input.mask_bounds, input.mask_radii, input.mask_fade, input.mask_fade_x);
    return vec4<f32>(0.0, 0.0, 0.0, input.opacity * saturate(0.5 - distance) * mask);
}

// --- surfaces --- //

struct SurfaceParams {
    bounds: Bounds,
    content_mask: Bounds,
}

@group(1) @binding(0) var<uniform> surface_locals: SurfaceParams;
@group(1) @binding(1) var t_y: texture_2d<f32>;
@group(1) @binding(2) var t_cb_cr: texture_2d<f32>;
@group(1) @binding(3) var s_surface: sampler;

const ycbcr_to_RGB = mat4x4<f32>(
    vec4<f32>( 1.0000f,  1.0000f,  1.0000f, 0.0),
    vec4<f32>( 0.0000f, -0.3441f,  1.7720f, 0.0),
    vec4<f32>( 1.4020f, -0.7141f,  0.0000f, 0.0),
    vec4<f32>(-0.7010f,  0.5291f, -0.8860f, 1.0),
);

struct SurfaceVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) texture_position: vec2<f32>,
    @location(3) clip_distances: vec4<f32>,
}

@vertex
fn vs_surface(@builtin(vertex_index) vertex_id: u32) -> SurfaceVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));

    var out = SurfaceVarying();
    out.position = to_device_position(unit_vertex, surface_locals.bounds);
    out.texture_position = unit_vertex;
    out.clip_distances = distance_from_clip_rect(unit_vertex, surface_locals.bounds, surface_locals.content_mask);
    return out;
}

@fragment
fn fs_surface(input: SurfaceVarying) -> @location(0) vec4<f32> {
    // Alpha clip after using the derivatives.
    if (any(input.clip_distances < vec4<f32>(0.0))) {
        return vec4<f32>(0.0);
    }

    let y_cb_cr = vec4<f32>(
        textureSampleLevel(t_y, s_surface, input.texture_position, 0.0).r,
        textureSampleLevel(t_cb_cr, s_surface, input.texture_position, 0.0).rg,
        1.0);

    return ycbcr_to_RGB * y_cb_cr;
}
