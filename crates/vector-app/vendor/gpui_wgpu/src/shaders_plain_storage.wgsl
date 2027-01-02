// Read field by field through bindings of their own: naga's GLSL gives a stage every function that
// uses its bindings, dead or not, and some GL compilers refuse those.
@group(1) @binding(0) var<storage, read> b_quads_plain: array<Quad>;
@group(1) @binding(0) var<storage, read> b_mono_sprites_plain: array<MonochromeSprite>;
@group(1) @binding(0) var<storage, read> b_poly_sprites_plain: array<PolychromeSprite>;

@vertex
fn vs_plain_quad(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) i: u32) -> PlainVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    return plain_quad(unit_vertex, b_quads_plain[i].bounds, b_quads_plain[i].content_mask, b_quads_plain[i].background.solid);
}

@vertex
fn vs_plain_gradient(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) i: u32) -> PlainGradientVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    return plain_gradient(unit_vertex, b_quads_plain[i].bounds, b_quads_plain[i].content_mask,
        b_quads_plain[i].background.gradient_angle_or_pattern_height,
        b_quads_plain[i].background.colors[0], b_quads_plain[i].background.colors[1]);
}

@vertex
fn vs_plain_glyph(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) i: u32) -> PlainGlyphVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    return plain_glyph(unit_vertex, b_mono_sprites_plain[i].bounds, b_mono_sprites_plain[i].content_mask,
        b_mono_sprites_plain[i].tile, b_mono_sprites_plain[i].color);
}

@vertex
fn vs_plain_picture(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) i: u32) -> PlainPictureVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    return plain_picture(unit_vertex, b_poly_sprites_plain[i].bounds, b_poly_sprites_plain[i].content_mask,
        b_poly_sprites_plain[i].tile, b_poly_sprites_plain[i].opacity);
}
