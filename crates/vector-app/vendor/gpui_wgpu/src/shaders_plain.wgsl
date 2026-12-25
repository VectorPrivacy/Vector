// Appended after `shaders.wgsl` and its instance transport, before the entry points of its own.

// --- plain quads, glyphs and pictures --- //

// One colour, a gradient, or a glyph's coverage, under a square clip: what `Scene::quad_runs` and
// `glyph_runs` sort out. The clip cuts the geometry, so the fragment stage tests nothing.

struct PlainVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) color: vec4<f32>,
}

fn plain_quad(unit_vertex: vec2<f32>, bounds: Bounds, mask: Bounds, solid: Hsla) -> PlainVarying {
    let corner = bounds.origin + unit_vertex * bounds.size;
    var out: PlainVarying;
    out.position = to_device_position_impl(clamp(corner, mask.origin, mask.origin + mask.size));
    out.color = blend_color(hsla_to_rgba(solid), 1.0);
    return out;
}

@fragment
fn fs_plain(input: PlainVarying) -> @location(0) vec4<f32> {
    return input.color;
}

struct PlainGradientVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) t: f32,
    @location(1) @interpolate(flat) color0: vec4<f32>,
    @location(2) @interpolate(flat) color1: vec4<f32>,
}

// A linear gradient mixed in sRGB; `bounds` places its colours whatever the mask leaves of it.
fn plain_gradient(unit_vertex: vec2<f32>, bounds: Bounds, mask: Bounds, angle: f32, stop0: LinearColorStop, stop1: LinearColorStop) -> PlainGradientVarying {
    let corner = bounds.origin + unit_vertex * bounds.size;
    let clipped = clamp(corner, mask.origin, mask.origin + mask.size);
    var out: PlainGradientVarying;
    out.position = to_device_position_impl(clipped);
    out.t = linear_gradient_t(angle, stop0.percentage, stop1.percentage, clipped, bounds);
    out.color0 = linear_to_srgba(hsla_to_rgba(stop0.color));
    out.color1 = linear_to_srgba(hsla_to_rgba(stop1.color));
    return out;
}

@fragment
fn fs_plain_gradient(input: PlainGradientVarying) -> @location(0) vec4<f32> {
    let mixed = mix(input.color0, input.color1, clamp(input.t, 0.0, 1.0));
    // `srgb_to_linear` without its power, the dearest thing a gradient does on a phone: this
    // quartic stays within a sixteenth of an 8-bit step of it.
    let c = mixed.rgb;
    let curve = (((-0.08400726 * c + 0.4615051) * c + 0.60143437) * c + 0.01935691) * c + 0.00156765;
    return blend_color(vec4<f32>(select(curve, c / 12.92, c < vec3<f32>(0.04045)), mixed.a), 1.0);
}

struct PlainGlyphVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) tile_position: vec2<f32>,
    @location(1) @interpolate(flat) color: vec4<f32>,
    @location(2) @interpolate(flat) correction: vec2<f32>,
}

fn plain_glyph(unit_vertex: vec2<f32>, bounds: Bounds, mask: Bounds, tile: AtlasTile, color: Hsla) -> PlainGlyphVarying {
    let corner = bounds.origin + unit_vertex * bounds.size;
    let clipped = clamp(corner, mask.origin, mask.origin + mask.size);
    var out: PlainGlyphVarying;
    out.position = to_device_position_impl(clipped);
    out.tile_position = to_tile_position(unit_vertex + (clipped - corner) / bounds.size, tile);
    out.color = hsla_to_rgba(color);
    out.correction = vec2<f32>(
        light_on_dark_contrast(gamma_params.grayscale_enhanced_contrast, out.color.rgb),
        color_brightness(out.color.rgb),
    );
    return out;
}

@fragment
fn fs_plain_glyph(input: PlainGlyphVarying) -> @location(0) vec4<f32> {
    let sample = textureSample(t_sprite, s_sprite, input.tile_position).r;
    return blend_color(input.color,
        apply_alpha_correction(enhance_contrast(sample, input.correction.x), input.correction.y, gamma_params.gamma_ratios));
}

struct PlainPictureVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) tile_position: vec2<f32>,
}

// The middle of an opaque picture: `Scene::picture_runs`.
fn plain_picture(unit_vertex: vec2<f32>, bounds: Bounds, mask: Bounds, tile: AtlasTile) -> PlainPictureVarying {
    let corner = bounds.origin + unit_vertex * bounds.size;
    let clipped = clamp(corner, mask.origin, mask.origin + mask.size);
    var out: PlainPictureVarying;
    out.position = to_device_position_impl(clipped);
    out.tile_position = to_tile_position(unit_vertex + (clipped - corner) / bounds.size, tile);
    return out;
}

@fragment
fn fs_plain_picture(input: PlainPictureVarying) -> @location(0) vec4<f32> {
    return vec4<f32>(textureSample(t_sprite, s_sprite, input.tile_position).rgb, 1.0);
}
