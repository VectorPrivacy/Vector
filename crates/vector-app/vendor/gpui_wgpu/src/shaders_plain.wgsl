// Appended after `shaders.wgsl` and its instance transport, before the entry points of its own.

// --- plain quads, glyphs and pictures --- //

// One colour, or a glyph's coverage, under a square clip: what `Scene::quad_runs` and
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
