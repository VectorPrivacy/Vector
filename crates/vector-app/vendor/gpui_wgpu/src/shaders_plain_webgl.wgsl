@vertex
fn vs_plain_quad(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) i: u32) -> PlainVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    let quad = load_quad(i);
    return plain_quad(unit_vertex, quad.bounds, quad.content_mask, quad.background.solid);
}

@vertex
fn vs_plain_gradient(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) i: u32) -> PlainGradientVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    let quad = load_quad(i);
    return plain_gradient(unit_vertex, quad.bounds, quad.content_mask, quad.background.gradient_angle_or_pattern_height,
        quad.background.colors[0], quad.background.colors[1]);
}

@vertex
fn vs_plain_glyph(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) i: u32) -> PlainGlyphVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    let sprite = load_mono_sprite(i);
    return plain_glyph(unit_vertex, sprite.bounds, sprite.content_mask, sprite.tile, sprite.color);
}

@vertex
fn vs_plain_picture(@builtin(vertex_index) vertex_id: u32, @builtin(instance_index) i: u32) -> PlainPictureVarying {
    let unit_vertex = vec2<f32>(f32(vertex_id & 1u), 0.5 * f32(vertex_id & 2u));
    let sprite = load_poly_sprite(i);
    return plain_picture(unit_vertex, sprite.bounds, sprite.content_mask, sprite.tile, sprite.opacity);
}
