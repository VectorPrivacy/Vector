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
    return blend_color(linear_gradient_at(0u, input.t, input.color0, input.color1), 1.0);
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
    out.correction = glyph_correction(out.color.rgb, tile.padding);
    return out;
}

@fragment
fn fs_plain_glyph(input: PlainGlyphVarying) -> @location(0) vec4<f32> {
    let sample = textureSample(t_sprite, s_sprite, input.tile_position).r;
    return blend_color(input.color, glyph_alpha(sample, input.correction));
}

struct PlainPictureVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) tile_position: vec2<f32>,
    // How much a black shade over it leaves of its colours: `Scene::shade_pictures`.
    @location(1) @interpolate(flat) shade: f32,
    // A texel to a pixel: nothing for a filter to mix.
    @location(2) @interpolate(flat) exact: u32,
}

// The middle of a picture: `Scene::picture_runs`.
fn plain_picture(unit_vertex: vec2<f32>, bounds: Bounds, mask: Bounds, tile: AtlasTile, shade: f32) -> PlainPictureVarying {
    let corner = bounds.origin + unit_vertex * bounds.size;
    let clipped = clamp(corner, mask.origin, mask.origin + mask.size);
    var out: PlainPictureVarying;
    out.position = to_device_position_impl(clipped);
    out.tile_position = to_tile_position(unit_vertex + (clipped - corner) / bounds.size, tile);
    out.shade = shade;
    let texels = vec2<f32>(tile.bounds.size);
    out.exact = u32(all(abs(bounds.size - texels) < vec2<f32>(0.001)) && all(abs(bounds.origin - round(bounds.origin)) < vec2<f32>(0.001)));
    return out;
}

@fragment
fn fs_plain_picture(input: PlainPictureVarying) -> @location(0) vec4<f32> {
    return vec4<f32>(textureSample(t_sprite, s_sprite, input.tile_position).rgb * input.shade, 1.0);
}

@fragment
fn fs_clear_picture(input: PlainPictureVarying) -> @location(0) vec4<f32> {
    var sample = textureSample(t_sprite, s_sprite, input.tile_position);
    if (input.exact == 0u) {
        sample = premultiplied_filter(sample, input.tile_position);
    }
    return blend_color(sample, input.shade);
}
