#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

float4 hsla_to_rgba(Hsla hsla);
float3 srgb_to_linear(float3 color);
float3 linear_to_srgb(float3 color);
float4 srgb_to_oklab(float4 color);
float4 oklab_to_srgb(float4 color);
float4 to_device_position(float2 unit_vertex, Bounds_ScaledPixels bounds,
                          constant Size_DevicePixels *viewport_size);
float4 to_device_position_transformed(float2 unit_vertex, Bounds_ScaledPixels bounds,
                          TransformationMatrix transformation,
                          constant Size_DevicePixels *input_viewport_size);

float2 to_tile_position(float2 unit_vertex, AtlasTile tile,
                        constant Size_DevicePixels *atlas_size);
float4 distance_from_clip_rect(float2 unit_vertex, Bounds_ScaledPixels bounds,
                               Bounds_ScaledPixels clip_bounds);
float4 distance_from_clip_rect_transformed(float2 unit_vertex, Bounds_ScaledPixels bounds,
                               Bounds_ScaledPixels clip_bounds, TransformationMatrix transformation);
float corner_dash_velocity(float dv1, float dv2);
float dash_alpha(float t, float period, float length, float dash_velocity,
                 float antialias_threshold);
float quarter_ellipse_sdf(float2 point, float2 radii);
float pick_corner_radius(float2 center_to_point, Corners_ScaledPixels corner_radii);
float quad_sdf(float2 point, Bounds_ScaledPixels bounds,
               Corners_ScaledPixels corner_radii);
float quad_sdf_impl(float2 center_to_point, float corner_radius);
float mask_alpha(float2 point, ContentMask_ScaledPixels mask);
float gaussian(float x, float sigma);
float2 erf(float2 x);
float blur_along_x(float x, float y, float sigma, float corner,
                   float2 half_size);
float4 over(float4 below, float4 above);
float radians(float degrees);
float4 fill_color(Background background, float2 position, Bounds_ScaledPixels bounds,
  float4 solid_color, float4 color0, float4 color1);

// Projection slots (`Scene::projections`): per slot, the homography's rows then its inverse's,
// each `w` one value of the slot's light.
#define PROJECTIONS_INDEX 7
float4 project_clip(float2 position, uint slot, constant Size_DevicePixels *viewport_size,
                    constant float4 *proj);
float2 unproject(float2 position, uint slot, constant float4 *proj);
float sheen_alpha(float2 point, Bounds_ScaledPixels bounds, Corners_ScaledPixels radii, uint slot,
                  constant float4 *proj);

struct GradientColor {
  float4 solid;
  float4 color0;
  float4 color1;
};
GradientColor prepare_fill_color(uint tag, uint color_space, Hsla solid, Hsla color0, Hsla color1);
float linear_gradient_t(Background background, float2 position, Bounds_ScaledPixels bounds);
float4 dithered(float4 color, float2 position);

struct QuadVertexOutput {
  uint quad_id [[flat]];
  float4 position [[position]];
  float4 border_color [[flat]];
  float4 background_solid [[flat]];
  float4 background_color0 [[flat]];
  float4 background_color1 [[flat]];
  float clip_distance [[clip_distance]][4];
};

struct QuadFragmentInput {
  uint quad_id [[flat]];
  float4 position [[position]];
  float4 border_color [[flat]];
  float4 background_solid [[flat]];
  float4 background_color0 [[flat]];
  float4 background_color1 [[flat]];
};

vertex QuadVertexOutput quad_vertex(uint unit_vertex_id [[vertex_id]],
                                    uint quad_id [[instance_id]],
                                    constant float2 *unit_vertices
                                    [[buffer(QuadInputIndex_Vertices)]],
                                    constant Quad *quads
                                    [[buffer(QuadInputIndex_Quads)]],
                                    constant Size_DevicePixels *viewport_size
                                    [[buffer(QuadInputIndex_ViewportSize)]],
                                    constant float4 *proj [[buffer(PROJECTIONS_INDEX)]]) {
  float2 unit_vertex = unit_vertices[unit_vertex_id];
  Quad quad = quads[quad_id];
  float4 device_position = project_clip(
      unit_vertex * float2(quad.bounds.size.width, quad.bounds.size.height) +
          float2(quad.bounds.origin.x, quad.bounds.origin.y),
      quad.background.pad, viewport_size, proj);
  float4 clip_distance = distance_from_clip_rect(unit_vertex, quad.bounds,
                                                 quad.content_mask.bounds);
  float4 border_color = hsla_to_rgba(quad.border_color);

  GradientColor gradient = prepare_fill_color(
    quad.background.tag,
    quad.background.color_space,
    quad.background.solid,
    quad.background.colors[0].color,
    quad.background.colors[1].color
  );

  return QuadVertexOutput{
      quad_id,
      device_position,
      border_color,
      gradient.solid,
      gradient.color0,
      gradient.color1,
      {clip_distance.x, clip_distance.y, clip_distance.z, clip_distance.w}};
}

float4 quad_color(QuadFragmentInput input, Quad quad, float2 at);

fragment float4 quad_fragment(QuadFragmentInput input [[stage_in]],
                              constant Quad *quads
                              [[buffer(QuadInputIndex_Quads)]],
                              constant float4 *proj [[buffer(PROJECTIONS_INDEX)]]) {
  Quad quad = quads[input.quad_id];
  float2 at = unproject(input.position.xy, quad.background.pad, proj);
  if (quad.background.tag == 4) {
    float cover = saturate(0.5 - quad_sdf(at, quad.bounds, quad.corner_radii));
    float4 color = input.background_solid;
    color.a *= sheen_alpha(at, quad.bounds, quad.corner_radii, quad.background.pad, proj) * cover *
               mask_alpha(at, quad.content_mask);
    return color;
  }
  float4 color = quad_color(input, quad, at);
  color.a *= mask_alpha(at, quad.content_mask);
  return color;
}

float4 quad_color(QuadFragmentInput input, Quad quad, float2 at) {
  float4 background_color = fill_color(quad.background, at, quad.bounds,
    input.background_solid, input.background_color0, input.background_color1);

  bool unrounded = quad.corner_radii.top_left == 0.0 &&
    quad.corner_radii.bottom_left == 0.0 &&
    quad.corner_radii.top_right == 0.0 &&
    quad.corner_radii.bottom_right == 0.0;

  // Fast path when the quad is not rounded and doesn't have any border
  if (quad.border_widths.top == 0.0 &&
      quad.border_widths.left == 0.0 &&
      quad.border_widths.right == 0.0 &&
      quad.border_widths.bottom == 0.0 &&
      unrounded) {
    return background_color;
  }

  float2 size = float2(quad.bounds.size.width, quad.bounds.size.height);
  float2 half_size = size / 2.0;
  float2 point = at - float2(quad.bounds.origin.x, quad.bounds.origin.y);
  float2 center_to_point = point - half_size;

  // Signed distance field threshold for inclusion of pixels. 0.5 is the
  // minimum distance between the center of the pixel and the edge.
  const float antialias_threshold = 0.5;

  // Radius of the nearest corner
  float corner_radius = pick_corner_radius(center_to_point, quad.corner_radii);

  // Width of the nearest borders
  float2 border = float2(
    center_to_point.x < 0.0 ? quad.border_widths.left : quad.border_widths.right,
    center_to_point.y < 0.0 ? quad.border_widths.top : quad.border_widths.bottom
  );

  // 0-width borders are reduced so that `inner_sdf >= antialias_threshold`.
  // The purpose of this is to not draw antialiasing pixels in this case.
  float2 reduced_border = float2(
    border.x == 0.0 ? -antialias_threshold : border.x,
    border.y == 0.0 ? -antialias_threshold : border.y);

  // Vector from the corner of the quad bounds to the point, after mirroring
  // the point into the bottom right quadrant. Both components are <= 0.
  float2 corner_to_point = fabs(center_to_point) - half_size;

  // Vector from the point to the center of the rounded corner's circle, also
  // mirrored into bottom right quadrant.
  float2 corner_center_to_point = corner_to_point + corner_radius;

  // Whether the nearest point on the border is rounded
  bool is_near_rounded_corner =
    corner_center_to_point.x >= 0.0 &&
    corner_center_to_point.y >= 0.0;

  // Vector from straight border inner corner to point.
  //
  // 0-width borders are turned into width -1 so that inner_sdf is > 1.0 near
  // the border. Without this, antialiasing pixels would be drawn.
  float2 straight_border_inner_corner_to_point = corner_to_point + reduced_border;

  // Whether the point is beyond the inner edge of the straight border
  bool is_beyond_inner_straight_border =
    straight_border_inner_corner_to_point.x > 0.0 ||
    straight_border_inner_corner_to_point.y > 0.0;


  // Whether the point is far enough inside the quad, such that the pixels are
  // not affected by the straight border.
  bool is_within_inner_straight_border =
    straight_border_inner_corner_to_point.x < -antialias_threshold &&
    straight_border_inner_corner_to_point.y < -antialias_threshold;

  // Fast path for points that must be part of the background
  if (is_within_inner_straight_border && !is_near_rounded_corner) {
    return background_color;
  }

  // Signed distance of the point to the outside edge of the quad's border
  float outer_sdf = quad_sdf_impl(corner_center_to_point, corner_radius);

  // Approximate signed distance of the point to the inside edge of the quad's
  // border. It is negative outside this edge (within the border), and
  // positive inside.
  //
  // This is not always an accurate signed distance:
  // * The rounded portions with varying border width use an approximation of
  //   nearest-point-on-ellipse.
  // * When it is quickly known to be outside the edge, -1.0 is used.
  float inner_sdf = 0.0;
  if (corner_center_to_point.x <= 0.0 || corner_center_to_point.y <= 0.0) {
    // Fast paths for straight borders
    inner_sdf = -max(straight_border_inner_corner_to_point.x,
                     straight_border_inner_corner_to_point.y);
  } else if (is_beyond_inner_straight_border) {
    // Fast path for points that must be outside the inner edge
    inner_sdf = -1.0;
  } else if (reduced_border.x == reduced_border.y) {
    // Fast path for circular inner edge.
    inner_sdf = -(outer_sdf + reduced_border.x);
  } else {
    float2 ellipse_radii = max(float2(0.0), float2(corner_radius) - reduced_border);
    inner_sdf = quarter_ellipse_sdf(corner_center_to_point, ellipse_radii);
  }

  // Negative when inside the border
  float border_sdf = max(inner_sdf, outer_sdf);

  float4 color = background_color;
  if (border_sdf < antialias_threshold) {
    float4 border_color = input.border_color;

    // Dashed border logic when border_style == 1
    if (quad.border_style == 1) {
      // Position along the perimeter in "dash space", where each dash
      // period has length 1
      float t = 0.0;

      // Total number of dash periods, so that the dash spacing can be
      // adjusted to evenly divide it
      float max_t = 0.0;

      // Border width is proportional to dash size. This is the behavior
      // used by browsers, but also avoids dashes from different segments
      // overlapping when dash size is smaller than the border width.
      //
      // Dash pattern: (2 * border width) dash, (1 * border width) gap
      const float dash_length_per_width = 2.0;
      const float dash_gap_per_width = 1.0;
      const float dash_period_per_width = dash_length_per_width + dash_gap_per_width;

      // Since the dash size is determined by border width, the density of
      // dashes varies. Multiplying a pixel distance by this returns a
      // position in dash space - it has units (dash period / pixels). So
      // a dash velocity of (1 / 10) is 1 dash every 10 pixels.
      float dash_velocity = 0.0;

      // Dividing this by the border width gives the dash velocity
      const float dv_numerator = 1.0 / dash_period_per_width;

      if (unrounded) {
        // When corners aren't rounded, the dashes are separately laid
        // out on each straight line, rather than around the whole
        // perimeter. This way each line starts and ends with a dash.
        bool is_horizontal = corner_center_to_point.x < corner_center_to_point.y;

        // Choosing the right border width for dashed borders.
        // TODO: A better solution exists taking a look at the whole file.
        // this does not fix single dashed borders at the corners
        float2 dashed_border = float2(
        fmax(quad.border_widths.bottom, quad.border_widths.top),
        fmax(quad.border_widths.right, quad.border_widths.left));

        float border_width = is_horizontal ? dashed_border.x : dashed_border.y;
        dash_velocity = dv_numerator / border_width;
        t = is_horizontal ? point.x : point.y;
        t *= dash_velocity;
        max_t = is_horizontal ? size.x : size.y;
        max_t *= dash_velocity;
      } else {
        // When corners are rounded, the dashes are laid out clockwise
        // around the whole perimeter.

        float r_tr = quad.corner_radii.top_right;
        float r_br = quad.corner_radii.bottom_right;
        float r_bl = quad.corner_radii.bottom_left;
        float r_tl = quad.corner_radii.top_left;

        float w_t = quad.border_widths.top;
        float w_r = quad.border_widths.right;
        float w_b = quad.border_widths.bottom;
        float w_l = quad.border_widths.left;

        // Straight side dash velocities
        float dv_t = w_t <= 0.0 ? 0.0 : dv_numerator / w_t;
        float dv_r = w_r <= 0.0 ? 0.0 : dv_numerator / w_r;
        float dv_b = w_b <= 0.0 ? 0.0 : dv_numerator / w_b;
        float dv_l = w_l <= 0.0 ? 0.0 : dv_numerator / w_l;

        // Straight side lengths in dash space
        float s_t = (size.x - r_tl - r_tr) * dv_t;
        float s_r = (size.y - r_tr - r_br) * dv_r;
        float s_b = (size.x - r_br - r_bl) * dv_b;
        float s_l = (size.y - r_bl - r_tl) * dv_l;

        float corner_dash_velocity_tr = corner_dash_velocity(dv_t, dv_r);
        float corner_dash_velocity_br = corner_dash_velocity(dv_b, dv_r);
        float corner_dash_velocity_bl = corner_dash_velocity(dv_b, dv_l);
        float corner_dash_velocity_tl = corner_dash_velocity(dv_t, dv_l);

        // Corner lengths in dash space
        float c_tr = r_tr * (M_PI_F / 2.0) * corner_dash_velocity_tr;
        float c_br = r_br * (M_PI_F / 2.0) * corner_dash_velocity_br;
        float c_bl = r_bl * (M_PI_F / 2.0) * corner_dash_velocity_bl;
        float c_tl = r_tl * (M_PI_F / 2.0) * corner_dash_velocity_tl;

        // Cumulative dash space upto each segment
        float upto_tr = s_t;
        float upto_r = upto_tr + c_tr;
        float upto_br = upto_r + s_r;
        float upto_b = upto_br + c_br;
        float upto_bl = upto_b + s_b;
        float upto_l = upto_bl + c_bl;
        float upto_tl = upto_l + s_l;
        max_t = upto_tl + c_tl;

        if (is_near_rounded_corner) {
          float radians = atan2(corner_center_to_point.y, corner_center_to_point.x);
          float corner_t = radians * corner_radius;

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
              // Subtracted because radians is pi/1 to 0 when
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
          bool is_horizontal = corner_center_to_point.x < corner_center_to_point.y;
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

      float dash_length = dash_length_per_width / dash_period_per_width;
      float desired_dash_gap = dash_gap_per_width / dash_period_per_width;

      // Straight borders should start and end with a dash, so max_t is
      // reduced to cause this.
      max_t -= unrounded ? dash_length : 0.0;
      if (max_t >= 1.0) {
        // Adjust dash gap to evenly divide max_t
        float dash_count = floor(max_t);
        float dash_period = max_t / dash_count;
        border_color.a *= dash_alpha(t, dash_period, dash_length, dash_velocity,
                                     antialias_threshold);
      } else if (unrounded) {
        // When there isn't enough space for the full gap between the
        // two start / end dashes of a straight border, reduce gap to
        // make them fit.
        float dash_gap = max_t - dash_length;
        if (dash_gap > 0.0) {
          float dash_period = dash_length + dash_gap;
          border_color.a *= dash_alpha(t, dash_period, dash_length, dash_velocity,
                                       antialias_threshold);
        }
      }
    }

    // Blend the border on top of the background and then linearly interpolate
    // between the two as we slide inside the background.
    float4 blended_border = over(background_color, border_color);
    color = mix(background_color, blended_border,
                saturate(antialias_threshold - inner_sdf));
  }

  return color * float4(1.0, 1.0, 1.0, saturate(antialias_threshold - outer_sdf));
}

// Returns the dash velocity of a corner given the dash velocity of the two
// sides, by returning the slower velocity (larger dashes).
//
// Since 0 is used for dash velocity when the border width is 0 (instead of
// +inf), this returns the other dash velocity in that case.
//
// An alternative to this might be to appropriately interpolate the dash
// velocity around the corner, but that seems overcomplicated.
float corner_dash_velocity(float dv1, float dv2) {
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
float dash_alpha(
    float t, float period, float length, float dash_velocity,
    float antialias_threshold) {
  float half_period = period / 2.0;
  float half_length = length / 2.0;
  // Value in [-half_period, half_period]
  // The dash is in [-half_length, half_length]
  float centered = fmod(t + half_period - half_length, period) - half_period;
  // Signed distance for the dash, negative values are inside the dash
  float signed_distance = abs(centered) - half_length;
  // Antialiased alpha based on the signed distance
  return saturate(antialias_threshold - signed_distance / dash_velocity);
}

// This approximates distance to the nearest point to a quarter ellipse in a way
// that is sufficient for anti-aliasing when the ellipse is not very eccentric.
// The components of `point` are expected to be positive.
//
// Negative on the outside and positive on the inside.
float quarter_ellipse_sdf(float2 point, float2 radii) {
  // Scale the space to treat the ellipse like a unit circle
  float2 circle_vec = point / radii;
  float unit_circle_sdf = length(circle_vec) - 1.0;
  // Approximate up-scaling of the length by using the average of the radii.
  //
  // TODO: A better solution would be to use the gradient of the implicit
  // function for an ellipse to approximate a scaling factor.
  return unit_circle_sdf * (radii.x + radii.y) * -0.5;
}

struct ShadowVertexOutput {
  float4 position [[position]];
  float4 color [[flat]];
  uint shadow_id [[flat]];
  float clip_distance [[clip_distance]][4];
};

struct ShadowFragmentInput {
  float4 position [[position]];
  float4 color [[flat]];
  uint shadow_id [[flat]];
};

vertex ShadowVertexOutput shadow_vertex(
    uint unit_vertex_id [[vertex_id]], uint shadow_id [[instance_id]],
    constant float2 *unit_vertices [[buffer(ShadowInputIndex_Vertices)]],
    constant Shadow *shadows [[buffer(ShadowInputIndex_Shadows)]],
    constant Size_DevicePixels *viewport_size
    [[buffer(ShadowInputIndex_ViewportSize)]]) {
  float2 unit_vertex = unit_vertices[unit_vertex_id];
  Shadow shadow = shadows[shadow_id];

  Bounds_ScaledPixels bounds;
  if (shadow.inset == 1u) {
    bounds = shadow.element_bounds;
  } else {
    // Leave room for the gaussian tail outside the shadow rect.
    float margin = 3. * shadow.blur_radius;
    bounds = shadow.bounds;
    bounds.origin.x -= margin;
    bounds.origin.y -= margin;
    bounds.size.width += 2. * margin;
    bounds.size.height += 2. * margin;
  }

  float4 device_position =
      to_device_position(unit_vertex, bounds, viewport_size);
  float4 clip_distance =
      distance_from_clip_rect(unit_vertex, bounds, shadow.content_mask.bounds);
  float4 color = hsla_to_rgba(shadow.color);

  return ShadowVertexOutput{
      device_position,
      color,
      shadow_id,
      {clip_distance.x, clip_distance.y, clip_distance.z, clip_distance.w}};
}

fragment float4 shadow_fragment(ShadowFragmentInput input [[stage_in]],
                                constant Shadow *shadows
                                [[buffer(ShadowInputIndex_Shadows)]]) {
  constant Shadow &shadow = shadows[input.shadow_id];

  float element_distance = 0.;
  if (shadow.inset != 0u) {
    element_distance = quad_sdf(input.position.xy, shadow.element_bounds,
                                shadow.element_corner_radii);
    // Under the element, a shadow drawn outside it only covers nothing.
    if (shadow.inset == 2u && element_distance <= -0.5) {
      return float4(0.);
    }
  }

  float2 origin = float2(shadow.bounds.origin.x, shadow.bounds.origin.y);
  float2 size = float2(shadow.bounds.size.width, shadow.bounds.size.height);
  float2 half_size = size / 2.;
  float2 center = origin + half_size;
  float2 point = input.position.xy - center;
  float corner_radius;
  if (point.x < 0.) {
    if (point.y < 0.) {
      corner_radius = shadow.corner_radii.top_left;
    } else {
      corner_radius = shadow.corner_radii.bottom_left;
    }
  } else {
    if (point.y < 0.) {
      corner_radius = shadow.corner_radii.top_right;
    } else {
      corner_radius = shadow.corner_radii.bottom_right;
    }
  }

  // Three blur radii in from every edge and corner, the shadow is all but solid (alpha within
  // 0.3% of 1, under an 8-bit step at shadow opacities): skip the samples.
  float max_radius = max(max(shadow.corner_radii.top_left, shadow.corner_radii.top_right),
                         max(shadow.corner_radii.bottom_right, shadow.corner_radii.bottom_left));
  bool2 clear = abs(point) < half_size - (3. * shadow.blur_radius + max_radius);

  float alpha;
  if (all(clear)) {
    alpha = 1.;
  } else if (shadow.blur_radius == 0.) {
    float distance = quad_sdf(input.position.xy, shadow.bounds, shadow.corner_radii);
    alpha = saturate(0.5 - distance);
  } else if (any(clear)) {
    // As far from every corner in one axis, the rounding can't reach: a sharp rect's blur,
    // which separates into one erf pair per axis.
    float scale = sqrt(0.5) / shadow.blur_radius;
    float2 edges = 0.5 * (erf((point + half_size) * scale) - erf((point - half_size) * scale));
    alpha = edges.x * edges.y;
  } else {
    // The signal is only non-zero in a limited range, so don't waste samples
    float low = point.y - half_size.y;
    float high = point.y + half_size.y;
    float start = clamp(-3. * shadow.blur_radius, low, high);
    float end = clamp(3. * shadow.blur_radius, low, high);

    // Accumulate samples (we can get away with surprisingly few samples)
    float step = (end - start) / 4.;
    float y = start + step * 0.5;
    alpha = 0.;
    for (int i = 0; i < 4; i++) {
      alpha += blur_along_x(point.x, point.y - y, shadow.blur_radius,
                            corner_radius, half_size) *
               gaussian(y, shadow.blur_radius) * step;
      y += step;
    }
  }

  if (shadow.inset == 1u) {
    // The inset shadow is the complement of the (blurred) hole rect, clipped to the element.
    // `saturate(0.5 - d)` gives a 1-pixel antialiased edge: d <= -0.5 -> 1, d >= 0.5 -> 0.
    alpha = 1. - alpha;
    alpha *= saturate(0.5 - element_distance);
  } else if (shadow.inset == 2u) {
    // A box's own shadow, as CSS draws it: outside its border box only.
    alpha *= saturate(0.5 + element_distance);
  }

  alpha *= mask_alpha(input.position.xy, shadow.content_mask);
  return input.color * float4(1., 1., 1., alpha);
}

struct UnderlineVertexOutput {
  float4 position [[position]];
  float4 color [[flat]];
  uint underline_id [[flat]];
  float clip_distance [[clip_distance]][4];
};

struct UnderlineFragmentInput {
  float4 position [[position]];
  float4 color [[flat]];
  uint underline_id [[flat]];
};

vertex UnderlineVertexOutput underline_vertex(
    uint unit_vertex_id [[vertex_id]], uint underline_id [[instance_id]],
    constant float2 *unit_vertices [[buffer(UnderlineInputIndex_Vertices)]],
    constant Underline *underlines [[buffer(UnderlineInputIndex_Underlines)]],
    constant Size_DevicePixels *viewport_size
    [[buffer(ShadowInputIndex_ViewportSize)]]) {
  float2 unit_vertex = unit_vertices[unit_vertex_id];
  Underline underline = underlines[underline_id];
  float4 device_position =
      to_device_position(unit_vertex, underline.bounds, viewport_size);
  float4 clip_distance = distance_from_clip_rect(unit_vertex, underline.bounds,
                                                 underline.content_mask.bounds);
  float4 color = hsla_to_rgba(underline.color);
  return UnderlineVertexOutput{
      device_position,
      color,
      underline_id,
      {clip_distance.x, clip_distance.y, clip_distance.z, clip_distance.w}};
}

fragment float4 underline_fragment(UnderlineFragmentInput input [[stage_in]],
                                   constant Underline *underlines
                                   [[buffer(UnderlineInputIndex_Underlines)]]) {
  const float WAVE_FREQUENCY = 2.0;
  const float WAVE_HEIGHT_RATIO = 0.8;

  Underline underline = underlines[input.underline_id];
  float mask = mask_alpha(input.position.xy, underline.content_mask);
  if (underline.wavy) {
    float half_thickness = underline.thickness * 0.5;
    float2 origin =
        float2(underline.bounds.origin.x, underline.bounds.origin.y);

    float2 st = ((input.position.xy - origin) / underline.bounds.size.height) -
                float2(0., 0.5);
    float frequency = (M_PI_F * WAVE_FREQUENCY * underline.thickness) / underline.bounds.size.height;
    float amplitude = (underline.thickness * WAVE_HEIGHT_RATIO) / underline.bounds.size.height;

    float sine = sin(st.x * frequency) * amplitude;
    float dSine = cos(st.x * frequency) * amplitude * frequency;
    float distance = (st.y - sine) / sqrt(1. + dSine * dSine);
    float distance_in_pixels = distance * underline.bounds.size.height;
    float distance_from_top_border = distance_in_pixels - half_thickness;
    float distance_from_bottom_border = distance_in_pixels + half_thickness;
    float alpha = saturate(
        0.5 - max(-distance_from_bottom_border, distance_from_top_border));
    return input.color * float4(1., 1., 1., alpha * mask);
  } else {
    return input.color * float4(1., 1., 1., mask);
  }
}

struct MonochromeSpriteVertexOutput {
  float4 position [[position]];
  float2 tile_position;
  float4 color [[flat]];
  float4 clip_distance;
  uint sprite_id [[flat]];
};

struct MonochromeSpriteFragmentInput {
  float4 position [[position]];
  float2 tile_position;
  float4 color [[flat]];
  float4 clip_distance;
  uint sprite_id [[flat]];
};

vertex MonochromeSpriteVertexOutput monochrome_sprite_vertex(
    uint unit_vertex_id [[vertex_id]], uint sprite_id [[instance_id]],
    constant float2 *unit_vertices [[buffer(SpriteInputIndex_Vertices)]],
    constant MonochromeSprite *sprites [[buffer(SpriteInputIndex_Sprites)]],
    constant Size_DevicePixels *viewport_size
    [[buffer(SpriteInputIndex_ViewportSize)]],
    constant Size_DevicePixels *atlas_size
    [[buffer(SpriteInputIndex_AtlasTextureSize)]],
    constant float4 *proj [[buffer(PROJECTIONS_INDEX)]]) {
  float2 unit_vertex = unit_vertices[unit_vertex_id];
  MonochromeSprite sprite = sprites[sprite_id];
  float2 flat_position =
      unit_vertex * float2(sprite.bounds.size.width, sprite.bounds.size.height) +
      float2(sprite.bounds.origin.x, sprite.bounds.origin.y);
  flat_position = float2(
      flat_position.x * sprite.transformation.rotation_scale[0][0] +
          flat_position.y * sprite.transformation.rotation_scale[0][1] + sprite.transformation.translation[0],
      flat_position.x * sprite.transformation.rotation_scale[1][0] +
          flat_position.y * sprite.transformation.rotation_scale[1][1] + sprite.transformation.translation[1]);
  float4 device_position = project_clip(flat_position, sprite.pad, viewport_size, proj);
  float4 clip_distance = distance_from_clip_rect_transformed(unit_vertex, sprite.bounds,
                                                 sprite.content_mask.bounds, sprite.transformation);
  float2 tile_position = to_tile_position(unit_vertex, sprite.tile, atlas_size);
  float4 color = hsla_to_rgba(sprite.color);
  return MonochromeSpriteVertexOutput{
      device_position,
      tile_position,
      color,
      {clip_distance.x, clip_distance.y, clip_distance.z, clip_distance.w},
      sprite_id};
}

fragment float4 monochrome_sprite_fragment(
    MonochromeSpriteFragmentInput input [[stage_in]],
    constant MonochromeSprite *sprites [[buffer(SpriteInputIndex_Sprites)]],
    texture2d<float> atlas_texture [[texture(SpriteInputIndex_AtlasTexture)]],
    constant float4 *proj [[buffer(PROJECTIONS_INDEX)]]) {
  if (any(input.clip_distance < float4(0.0))) {
    return float4(0.0);
  }

  constexpr sampler atlas_texture_sampler(mag_filter::linear,
                                          min_filter::linear);
  float4 sample =
      atlas_texture.sample(atlas_texture_sampler, input.tile_position);
  float4 color = input.color;
  MonochromeSprite sprite = sprites[input.sprite_id];
  color.a *= sample.a * mask_alpha(unproject(input.position.xy, sprite.pad, proj), sprite.content_mask);
  return color;
}

// What `Scene::quad_runs`, `glyph_runs` and `picture_runs` sort out: one colour, a gradient, or a
// tile, under a square clip. The clip cuts the geometry, so the fragment stage reads no instance.

struct PlainQuadOutput {
  float4 position [[position]];
  float4 color [[flat]];
};

float2 clip_corner(float2 corner, Bounds_ScaledPixels clip) {
  float2 lo = float2(clip.origin.x, clip.origin.y);
  return clamp(corner, lo, lo + float2(clip.size.width, clip.size.height));
}

vertex PlainQuadOutput plain_quad_vertex(uint unit_vertex_id [[vertex_id]],
                                         uint quad_id [[instance_id]],
                                         constant float2 *unit_vertices
                                         [[buffer(QuadInputIndex_Vertices)]],
                                         constant Quad *quads
                                         [[buffer(QuadInputIndex_Quads)]],
                                         constant Size_DevicePixels *viewport_size
                                         [[buffer(QuadInputIndex_ViewportSize)]]) {
  constant Quad &quad = quads[quad_id];
  float2 corner = unit_vertices[unit_vertex_id] * float2(quad.bounds.size.width, quad.bounds.size.height) +
                  float2(quad.bounds.origin.x, quad.bounds.origin.y);
  return PlainQuadOutput{
      project_clip(clip_corner(corner, quad.content_mask.bounds), 0, viewport_size, nullptr),
      hsla_to_rgba(quad.background.solid)};
}

fragment float4 plain_quad_fragment(PlainQuadOutput input [[stage_in]]) {
  return input.color;
}

struct PlainGradientOutput {
  float4 position [[position]];
  float t;
  float4 color0 [[flat]];
  float4 color1 [[flat]];
};

// A linear gradient mixed in sRGB; its own bounds place its colours whatever the mask leaves of it.
vertex PlainGradientOutput plain_gradient_vertex(uint unit_vertex_id [[vertex_id]],
                                                 uint quad_id [[instance_id]],
                                                 constant float2 *unit_vertices
                                                 [[buffer(QuadInputIndex_Vertices)]],
                                                 constant Quad *quads
                                                 [[buffer(QuadInputIndex_Quads)]],
                                                 constant Size_DevicePixels *viewport_size
                                                 [[buffer(QuadInputIndex_ViewportSize)]]) {
  constant Quad &quad = quads[quad_id];
  float2 corner = clip_corner(unit_vertices[unit_vertex_id] * float2(quad.bounds.size.width, quad.bounds.size.height) +
                  float2(quad.bounds.origin.x, quad.bounds.origin.y), quad.content_mask.bounds);
  return PlainGradientOutput{
      project_clip(corner, 0, viewport_size, nullptr),
      linear_gradient_t(quad.background, corner, quad.bounds),
      hsla_to_rgba(quad.background.colors[0].color),
      hsla_to_rgba(quad.background.colors[1].color)};
}

fragment float4 plain_gradient_fragment(PlainGradientOutput input [[stage_in]]) {
  return dithered(mix(input.color0, input.color1, saturate(input.t)), input.position.xy);
}

// Where the four texels the filter mixes are not all opaque, mix them premultiplied, as a
// browser or the compositor does: a clear texel's colour must not bleed a dark fringe into
// the edge. Opaque texels, and clear ones, mix the same either way and keep the sampler's own result.
float4 premultiplied_filter(float4 sample, texture2d<float> atlas_texture, float2 at) {
  if (sample.a < 1.0 && sample.a > 0.0) {
    float2 size = float2(atlas_texture.get_width(), atlas_texture.get_height());
    float2 p = at * size - 0.5;
    float2 f = fract(p);
    int2 i0 = int2(floor(p));
    int2 hi = int2(size) - 1;
    uint2 a = uint2(clamp(i0, int2(0), hi));
    uint2 b = uint2(clamp(i0 + 1, int2(0), hi));
    float4 t00 = atlas_texture.read(uint2(a.x, a.y));
    float4 t10 = atlas_texture.read(uint2(b.x, a.y));
    float4 t01 = atlas_texture.read(uint2(a.x, b.y));
    float4 t11 = atlas_texture.read(uint2(b.x, b.y));
    float4 p00 = float4(t00.rgb * t00.a, t00.a);
    float4 p10 = float4(t10.rgb * t10.a, t10.a);
    float4 p01 = float4(t01.rgb * t01.a, t01.a);
    float4 p11 = float4(t11.rgb * t11.a, t11.a);
    float4 mixed = mix(mix(p00, p10, f.x), mix(p01, p11, f.x), f.y);
    sample = mixed.a > 0.0 ? float4(mixed.rgb / mixed.a, mixed.a) : float4(0.0);
  }
  return sample;
}

struct PlainPictureOutput {
  float4 position [[position]];
  float2 tile_position;
  // How much a black shade over it leaves of its colours: `Scene::shade_pictures`.
  float shade [[flat]];
  // A texel to a pixel: nothing for a filter to mix.
  uint exact [[flat]];
};

// The middle of a picture: `Scene::picture_runs`.
vertex PlainPictureOutput plain_picture_vertex(
    uint unit_vertex_id [[vertex_id]], uint sprite_id [[instance_id]],
    constant float2 *unit_vertices [[buffer(SpriteInputIndex_Vertices)]],
    constant PolychromeSprite *sprites [[buffer(SpriteInputIndex_Sprites)]],
    constant Size_DevicePixels *viewport_size
    [[buffer(SpriteInputIndex_ViewportSize)]],
    constant Size_DevicePixels *atlas_size
    [[buffer(SpriteInputIndex_AtlasTextureSize)]]) {
  float2 unit_vertex = unit_vertices[unit_vertex_id];
  constant PolychromeSprite &sprite = sprites[sprite_id];
  float2 size = float2(sprite.bounds.size.width, sprite.bounds.size.height);
  float2 origin = float2(sprite.bounds.origin.x, sprite.bounds.origin.y);
  float2 texels = float2(sprite.tile.bounds.size.width, sprite.tile.bounds.size.height);
  float2 corner = unit_vertex * size + origin;
  float2 clipped = clip_corner(corner, sprite.content_mask.bounds);
  return PlainPictureOutput{
      project_clip(clipped, 0, viewport_size, nullptr),
      to_tile_position(unit_vertex + (clipped - corner) / size, sprite.tile, atlas_size),
      sprite.opacity,
      uint(all(abs(size - texels) < 0.001) && all(abs(origin - round(origin)) < 0.001))};
}

fragment float4 plain_picture_fragment(
    PlainPictureOutput input [[stage_in]],
    texture2d<float> atlas_texture [[texture(SpriteInputIndex_AtlasTexture)]]) {
  constexpr sampler atlas_texture_sampler(mag_filter::linear,
                                          min_filter::linear);
  return float4(atlas_texture.sample(atlas_texture_sampler, input.tile_position).rgb * input.shade, 1.);
}

fragment float4 clear_picture_fragment(
    PlainPictureOutput input [[stage_in]],
    texture2d<float> atlas_texture [[texture(SpriteInputIndex_AtlasTexture)]]) {
  constexpr sampler atlas_texture_sampler(mag_filter::linear,
                                          min_filter::linear);
  float4 sample = atlas_texture.sample(atlas_texture_sampler, input.tile_position);
  if (!input.exact) {
    sample = premultiplied_filter(sample, atlas_texture, input.tile_position);
  }
  return float4(sample.rgb, sample.a * input.shade);
}

struct PlainGlyphOutput {
  float4 position [[position]];
  float2 tile_position;
  float4 color [[flat]];
};

vertex PlainGlyphOutput plain_glyph_vertex(
    uint unit_vertex_id [[vertex_id]], uint sprite_id [[instance_id]],
    constant float2 *unit_vertices [[buffer(SpriteInputIndex_Vertices)]],
    constant MonochromeSprite *sprites [[buffer(SpriteInputIndex_Sprites)]],
    constant Size_DevicePixels *viewport_size
    [[buffer(SpriteInputIndex_ViewportSize)]],
    constant Size_DevicePixels *atlas_size
    [[buffer(SpriteInputIndex_AtlasTextureSize)]]) {
  float2 unit_vertex = unit_vertices[unit_vertex_id];
  constant MonochromeSprite &sprite = sprites[sprite_id];
  float2 size = float2(sprite.bounds.size.width, sprite.bounds.size.height);
  float2 corner = unit_vertex * size + float2(sprite.bounds.origin.x, sprite.bounds.origin.y);
  float2 clipped = clip_corner(corner, sprite.content_mask.bounds);
  return PlainGlyphOutput{
      project_clip(clipped, 0, viewport_size, nullptr),
      to_tile_position(unit_vertex + (clipped - corner) / size, sprite.tile, atlas_size),
      hsla_to_rgba(sprite.color)};
}

fragment float4 plain_glyph_fragment(
    PlainGlyphOutput input [[stage_in]],
    texture2d<float> atlas_texture [[texture(SpriteInputIndex_AtlasTexture)]]) {
  constexpr sampler atlas_texture_sampler(mag_filter::linear,
                                          min_filter::linear);
  float4 color = input.color;
  color.a *= atlas_texture.sample(atlas_texture_sampler, input.tile_position).a;
  return color;
}

struct PolychromeSpriteVertexOutput {
  float4 position [[position]];
  float2 tile_position;
  uint sprite_id [[flat]];
  float clip_distance [[clip_distance]][4];
};

struct PolychromeSpriteFragmentInput {
  float4 position [[position]];
  float2 tile_position;
  uint sprite_id [[flat]];
};

vertex PolychromeSpriteVertexOutput polychrome_sprite_vertex(
    uint unit_vertex_id [[vertex_id]], uint sprite_id [[instance_id]],
    constant float2 *unit_vertices [[buffer(SpriteInputIndex_Vertices)]],
    constant PolychromeSprite *sprites [[buffer(SpriteInputIndex_Sprites)]],
    constant Size_DevicePixels *viewport_size
    [[buffer(SpriteInputIndex_ViewportSize)]],
    constant Size_DevicePixels *atlas_size
    [[buffer(SpriteInputIndex_AtlasTextureSize)]],
    constant float4 *proj [[buffer(PROJECTIONS_INDEX)]]) {

  float2 unit_vertex = unit_vertices[unit_vertex_id];
  PolychromeSprite sprite = sprites[sprite_id];
  float4 device_position = project_clip(
      unit_vertex * float2(sprite.bounds.size.width, sprite.bounds.size.height) +
          float2(sprite.bounds.origin.x, sprite.bounds.origin.y),
      sprite.grayscale >> 8, viewport_size, proj);
  float4 clip_distance = distance_from_clip_rect(unit_vertex, sprite.bounds,
                                                 sprite.content_mask.bounds);
  float2 tile_position = to_tile_position(unit_vertex, sprite.tile, atlas_size);
  return PolychromeSpriteVertexOutput{
      device_position,
      tile_position,
      sprite_id,
      {clip_distance.x, clip_distance.y, clip_distance.z, clip_distance.w}};
}

fragment float4 polychrome_sprite_fragment(
    PolychromeSpriteFragmentInput input [[stage_in]],
    constant PolychromeSprite *sprites [[buffer(SpriteInputIndex_Sprites)]],
    texture2d<float> atlas_texture [[texture(SpriteInputIndex_AtlasTexture)]],
    constant float4 *proj [[buffer(PROJECTIONS_INDEX)]]) {
  PolychromeSprite sprite = sprites[input.sprite_id];
  float2 at = unproject(input.position.xy, sprite.grayscale >> 8, proj);
  constexpr sampler atlas_texture_sampler(mag_filter::linear,
                                          min_filter::linear);
  float4 sample =
      atlas_texture.sample(atlas_texture_sampler, input.tile_position);
  sample = premultiplied_filter(sample, atlas_texture, input.tile_position);
  float distance = quad_sdf(at, sprite.bounds, sprite.corner_radii);

  float4 color = sample;
  if (sprite.grayscale & 1) {
    float grayscale = 0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b;
    color.r = grayscale;
    color.g = grayscale;
    color.b = grayscale;
  }
  color.a *= sprite.opacity * saturate(0.5 - distance) * mask_alpha(at, sprite.content_mask);
  return color;
}

// Coverage taken out of what is drawn under it, color and alpha alike (the hole pipeline
// blends by one minus source alpha): the native view below the window shows through it.
fragment float4 polychrome_hole_fragment(
    PolychromeSpriteFragmentInput input [[stage_in]],
    constant PolychromeSprite *sprites [[buffer(SpriteInputIndex_Sprites)]],
    constant float4 *proj [[buffer(PROJECTIONS_INDEX)]]) {
  PolychromeSprite sprite = sprites[input.sprite_id];
  float2 at = unproject(input.position.xy, sprite.grayscale >> 8, proj);
  float distance = quad_sdf(at, sprite.bounds, sprite.corner_radii);
  return float4(0.0, 0.0, 0.0, sprite.opacity * saturate(0.5 - distance) * mask_alpha(at, sprite.content_mask));
}

struct PathRasterizationVertexOutput {
  float4 position [[position]];
  float2 st_position;
  uint vertex_id [[flat]];
  float clip_rect_distance [[clip_distance]][4];
};

struct PathRasterizationFragmentInput {
  float4 position [[position]];
  float2 st_position;
  uint vertex_id [[flat]];
};

vertex PathRasterizationVertexOutput path_rasterization_vertex(
  uint vertex_id [[vertex_id]],
  constant PathRasterizationVertex *vertices [[buffer(PathRasterizationInputIndex_Vertices)]],
  constant Size_DevicePixels *atlas_size [[buffer(PathRasterizationInputIndex_ViewportSize)]]
) {
  PathRasterizationVertex v = vertices[vertex_id];
  float2 vertex_position = float2(v.xy_position.x, v.xy_position.y);
  float4 position = float4(
    vertex_position * float2(2. / atlas_size->width, -2. / atlas_size->height) + float2(-1., 1.),
    0.,
    1.
  );
  return PathRasterizationVertexOutput{
      position,
      float2(v.st_position.x, v.st_position.y),
      vertex_id,
      {
        v.xy_position.x - v.bounds.origin.x,
        v.bounds.origin.x + v.bounds.size.width - v.xy_position.x,
        v.xy_position.y - v.bounds.origin.y,
        v.bounds.origin.y + v.bounds.size.height - v.xy_position.y
      }
  };
}

fragment float4 path_rasterization_fragment(
  PathRasterizationFragmentInput input [[stage_in]],
  constant PathRasterizationVertex *vertices [[buffer(PathRasterizationInputIndex_Vertices)]],
  constant float2 *origin [[buffer(PathRasterizationInputIndex_Origin)]]
) {
  float2 dx = dfdx(input.st_position);
  float2 dy = dfdy(input.st_position);

  PathRasterizationVertex v = vertices[input.vertex_id];
  Background background = v.color;
  Bounds_ScaledPixels path_bounds = v.bounds;
  float alpha;
  if (length(float2(dx.x, dy.x)) < 0.001) {
    alpha = 1.0;
  } else {
    float2 gradient = float2(
      (2. * input.st_position.x) * dx.x - dx.y,
      (2. * input.st_position.x) * dy.x - dy.y
    );
    float f = (input.st_position.x * input.st_position.x) - input.st_position.y;
    float distance = f / length(gradient);
    alpha = saturate(0.5 - distance);
  }

  GradientColor gradient_color = prepare_fill_color(
    background.tag,
    background.color_space,
    background.solid,
    background.colors[0].color,
    background.colors[1].color
  );

  float4 color = fill_color(
    background,
    input.position.xy + *origin,
    path_bounds,
    gradient_color.solid,
    gradient_color.color0,
    gradient_color.color1
  );
  return float4(color.rgb * color.a * alpha, alpha * color.a);
}

struct PathSpriteVertexOutput {
  float4 position [[position]];
  float2 texture_coords;
};

vertex PathSpriteVertexOutput path_sprite_vertex(
  uint unit_vertex_id [[vertex_id]],
  uint sprite_id [[instance_id]],
  constant float2 *unit_vertices [[buffer(SpriteInputIndex_Vertices)]],
  constant PathSprite *sprites [[buffer(SpriteInputIndex_Sprites)]],
  constant Size_DevicePixels *viewport_size [[buffer(SpriteInputIndex_ViewportSize)]],
  constant float4 *path_texture [[buffer(SpriteInputIndex_PathTexture)]]
) {
  float2 unit_vertex = unit_vertices[unit_vertex_id];
  PathSprite sprite = sprites[sprite_id];
  // Don't apply content mask because it was already accounted for when
  // rasterizing the path.
  float4 device_position =
      to_device_position(unit_vertex, sprite.bounds, viewport_size);

  float2 screen_position = float2(sprite.bounds.origin.x, sprite.bounds.origin.y) + unit_vertex * float2(sprite.bounds.size.width, sprite.bounds.size.height);
  // The texture covers the paths' reach: its corner on screen, then its size.
  float2 texture_coords = (screen_position - path_texture->xy) / path_texture->zw;

  return PathSpriteVertexOutput{
    device_position,
    texture_coords
  };
}

fragment float4 path_sprite_fragment(
  PathSpriteVertexOutput input [[stage_in]],
  texture2d<float> intermediate_texture [[texture(SpriteInputIndex_AtlasTexture)]]
) {
  constexpr sampler intermediate_texture_sampler(mag_filter::linear, min_filter::linear);
  return intermediate_texture.sample(intermediate_texture_sampler, input.texture_coords);
}

struct SurfaceVertexOutput {
  float4 position [[position]];
  float2 texture_position;
  float clip_distance [[clip_distance]][4];
};

struct SurfaceFragmentInput {
  float4 position [[position]];
  float2 texture_position;
};

vertex SurfaceVertexOutput surface_vertex(
    uint unit_vertex_id [[vertex_id]], uint surface_id [[instance_id]],
    constant float2 *unit_vertices [[buffer(SurfaceInputIndex_Vertices)]],
    constant SurfaceBounds *surfaces [[buffer(SurfaceInputIndex_Surfaces)]],
    constant Size_DevicePixels *viewport_size
    [[buffer(SurfaceInputIndex_ViewportSize)]],
    constant Size_DevicePixels *texture_size
    [[buffer(SurfaceInputIndex_TextureSize)]]) {
  float2 unit_vertex = unit_vertices[unit_vertex_id];
  SurfaceBounds surface = surfaces[surface_id];
  float4 device_position =
      to_device_position(unit_vertex, surface.bounds, viewport_size);
  float4 clip_distance = distance_from_clip_rect(unit_vertex, surface.bounds,
                                                 surface.content_mask.bounds);
  // We are going to copy the whole texture, so the texture position corresponds
  // to the current vertex of the unit triangle.
  float2 texture_position = unit_vertex;
  return SurfaceVertexOutput{
      device_position,
      texture_position,
      {clip_distance.x, clip_distance.y, clip_distance.z, clip_distance.w}};
}

fragment float4 surface_fragment(SurfaceFragmentInput input [[stage_in]],
                                 texture2d<float> y_texture
                                 [[texture(SurfaceInputIndex_YTexture)]],
                                 texture2d<float> cb_cr_texture
                                 [[texture(SurfaceInputIndex_CbCrTexture)]]) {
  constexpr sampler texture_sampler(mag_filter::linear, min_filter::linear);
  const float4x4 ycbcrToRGBTransform =
      float4x4(float4(+1.0000f, +1.0000f, +1.0000f, +0.0000f),
               float4(+0.0000f, -0.3441f, +1.7720f, +0.0000f),
               float4(+1.4020f, -0.7141f, +0.0000f, +0.0000f),
               float4(-0.7010f, +0.5291f, -0.8860f, +1.0000f));
  float4 ycbcr = float4(
      y_texture.sample(texture_sampler, input.texture_position).r,
      cb_cr_texture.sample(texture_sampler, input.texture_position).rg, 1.0);

  return ycbcrToRGBTransform * ycbcr;
}

float4 hsla_to_rgba(Hsla hsla) {
  float h = hsla.h * 6.0; // Now, it's an angle but scaled in [0, 6) range
  float s = hsla.s;
  float l = hsla.l;
  float a = hsla.a;

  float c = (1.0 - fabs(2.0 * l - 1.0)) * s;
  float x = c * (1.0 - fabs(fmod(h, 2.0) - 1.0));
  float m = l - c / 2.0;

  float r = 0.0;
  float g = 0.0;
  float b = 0.0;

  if (h >= 0.0 && h < 1.0) {
    r = c;
    g = x;
    b = 0.0;
  } else if (h >= 1.0 && h < 2.0) {
    r = x;
    g = c;
    b = 0.0;
  } else if (h >= 2.0 && h < 3.0) {
    r = 0.0;
    g = c;
    b = x;
  } else if (h >= 3.0 && h < 4.0) {
    r = 0.0;
    g = x;
    b = c;
  } else if (h >= 4.0 && h < 5.0) {
    r = x;
    g = 0.0;
    b = c;
  } else {
    r = c;
    g = 0.0;
    b = x;
  }

  float4 rgba;
  rgba.x = (r + m);
  rgba.y = (g + m);
  rgba.z = (b + m);
  rgba.w = a;
  return rgba;
}

float3 srgb_to_linear(float3 color) {
  return pow(color, float3(2.2));
}

float3 linear_to_srgb(float3 color) {
  return pow(color, float3(1.0 / 2.2));
}

// Converts a sRGB color to the Oklab color space.
// Reference: https://bottosson.github.io/posts/oklab/#converting-from-linear-srgb-to-oklab
float4 srgb_to_oklab(float4 color) {
  // Convert non-linear sRGB to linear sRGB
  color = float4(srgb_to_linear(color.rgb), color.a);

  float l = 0.4122214708 * color.r + 0.5363325363 * color.g + 0.0514459929 * color.b;
  float m = 0.2119034982 * color.r + 0.6806995451 * color.g + 0.1073969566 * color.b;
  float s = 0.0883024619 * color.r + 0.2817188376 * color.g + 0.6299787005 * color.b;

  float l_ = pow(l, 1.0/3.0);
  float m_ = pow(m, 1.0/3.0);
  float s_ = pow(s, 1.0/3.0);

  return float4(
   	0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
   	1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
   	0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
   	color.a
  );
}

// Converts an Oklab color to the sRGB color space.
float4 oklab_to_srgb(float4 color) {
  float l_ = color.r + 0.3963377774 * color.g + 0.2158037573 * color.b;
  float m_ = color.r - 0.1055613458 * color.g - 0.0638541728 * color.b;
  float s_ = color.r - 0.0894841775 * color.g - 1.2914855480 * color.b;

  float l = l_ * l_ * l_;
  float m = m_ * m_ * m_;
  float s = s_ * s_ * s_;

  float3 linear_rgb = float3(
   	4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
   	-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
   	-0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s
  );

  // Convert linear sRGB to non-linear sRGB
  return float4(linear_to_srgb(linear_rgb), color.a);
}

float4 to_device_position(float2 unit_vertex, Bounds_ScaledPixels bounds,
                          constant Size_DevicePixels *input_viewport_size) {
  float2 position =
      unit_vertex * float2(bounds.size.width, bounds.size.height) +
      float2(bounds.origin.x, bounds.origin.y);
  float2 viewport_size = float2((float)input_viewport_size->width,
                                (float)input_viewport_size->height);
  float2 device_position =
      position / viewport_size * float2(2., -2.) + float2(-1., 1.);
  return float4(device_position, 0., 1.);
}

float4 project_clip(float2 position, uint slot, constant Size_DevicePixels *viewport_size,
                    constant float4 *proj) {
  float2 size = float2((float)viewport_size->width, (float)viewport_size->height);
  if (slot == 0) {
    return float4(position / size * float2(2., -2.) + float2(-1., 1.), 0., 1.);
  }
  uint b = (slot - 1) * 6;
  float3 v = float3(position, 1.);
  float w = dot(proj[b + 2].xyz, v);
  float2 p = float2(dot(proj[b].xyz, v), dot(proj[b + 1].xyz, v)) / w;
  return float4(p / size * float2(2., -2.) + float2(-1., 1.), 0., 1.) * w;
}

float2 unproject(float2 position, uint slot, constant float4 *proj) {
  if (slot == 0) {
    return position;
  }
  uint b = (slot - 1) * 6 + 3;
  float3 v = float3(position, 1.);
  float w = dot(proj[b + 2].xyz, v);
  return float2(dot(proj[b].xyz, v), dot(proj[b + 1].xyz, v)) / w;
}

// As `sheen_alpha` in shaders.wgsl.
float sheen_alpha(float2 point, Bounds_ScaledPixels bounds, Corners_ScaledPixels radii, uint slot,
                  constant float4 *proj) {
  if (slot == 0) {
    return 0.;
  }
  uint b = (slot - 1) * 6;
  float2 at = float2(proj[b].w, proj[b + 1].w);
  float strength = proj[b + 2].w;
  float2 lean = float2(proj[b + 3].w, proj[b + 4].w);
  float2 size = max(float2(bounds.size.width, bounds.size.height), float2(1.));
  float2 p = point - float2(bounds.origin.x, bounds.origin.y);
  float2 dir = float2(0.9397, 0.3420);
  float t = abs(dot(p - size * (1.25 - 1.5 * at), dir)) / (2.5 * dot(size, dir));
  float streak = t < 0.05 ? mix(0.38, 0.08, t / 0.05) : (t < 0.18 ? mix(0.08, 0., (t - 0.05) / 0.13) : 0.);
  float s = length(p - size * (1. - at)) / length(size);
  float glare = s < 0.35 ? mix(0.065, 0.008, s / 0.35) : (s < 0.6 ? mix(0.008, 0., (s - 0.35) / 0.25) : 0.);
  float edge = max(-quad_sdf(point, bounds, radii), 0.);
  float2 n = (p - size * 0.5) / (size * 0.5);
  float facing = max(dot(n / max(length(n), 1e-4), lean), 0.);
  float rim = exp(-edge / 1.5) * facing * 0.3;
  return (streak * 0.42 + glare * 0.5 + rim) * strength;
}

float4 to_device_position_transformed(float2 unit_vertex, Bounds_ScaledPixels bounds,
                          TransformationMatrix transformation,
                          constant Size_DevicePixels *input_viewport_size) {
  float2 position =
      unit_vertex * float2(bounds.size.width, bounds.size.height) +
      float2(bounds.origin.x, bounds.origin.y);

  // Apply the transformation matrix to the position via matrix multiplication.
  float2 transformed_position = float2(0, 0);
  transformed_position[0] = position[0] * transformation.rotation_scale[0][0] + position[1] * transformation.rotation_scale[0][1];
  transformed_position[1] = position[0] * transformation.rotation_scale[1][0] + position[1] * transformation.rotation_scale[1][1];

  // Add in the translation component of the transformation matrix.
  transformed_position[0] += transformation.translation[0];
  transformed_position[1] += transformation.translation[1];

  float2 viewport_size = float2((float)input_viewport_size->width,
                                (float)input_viewport_size->height);
  float2 device_position =
      transformed_position / viewport_size * float2(2., -2.) + float2(-1., 1.);
  return float4(device_position, 0., 1.);
}


float2 to_tile_position(float2 unit_vertex, AtlasTile tile,
                        constant Size_DevicePixels *atlas_size) {
  float2 tile_origin = float2(tile.bounds.origin.x, tile.bounds.origin.y);
  float2 tile_size = float2(tile.bounds.size.width, tile.bounds.size.height);
  return (tile_origin + unit_vertex * tile_size) /
         float2((float)atlas_size->width, (float)atlas_size->height);
}

// Selects corner radius based on quadrant.
float pick_corner_radius(float2 center_to_point, Corners_ScaledPixels corner_radii) {
  if (center_to_point.x < 0.) {
    if (center_to_point.y < 0.) {
      return corner_radii.top_left;
    } else {
      return corner_radii.bottom_left;
    }
  } else {
    if (center_to_point.y < 0.) {
      return corner_radii.top_right;
    } else {
      return corner_radii.bottom_right;
    }
  }
}

// Signed distance of the point to the quad's border - positive outside the
// border, and negative inside.
float quad_sdf(float2 point, Bounds_ScaledPixels bounds,
               Corners_ScaledPixels corner_radii) {
    float2 half_size = float2(bounds.size.width, bounds.size.height) / 2.0;
    float2 center = float2(bounds.origin.x, bounds.origin.y) + half_size;
    float2 center_to_point = point - center;
    float corner_radius = pick_corner_radius(center_to_point, corner_radii);
    float2 corner_to_point = fabs(center_to_point) - half_size;
    float2 corner_center_to_point = corner_to_point + corner_radius;
    return quad_sdf_impl(corner_center_to_point, corner_radius);
}

// Implementation of quad signed distance field
float quad_sdf_impl(float2 corner_center_to_point, float corner_radius) {
    if (corner_radius == 0.0) {
        // Fast path for unrounded corners
        return max(corner_center_to_point.x, corner_center_to_point.y);
    } else {
        // Signed distance of the point from a quad that is inset by corner_radius
        // It is negative inside this quad, and positive outside
        float signed_distance_to_inset_quad =
            // 0 inside the inset quad, and positive outside
            length(max(float2(0.0), corner_center_to_point)) +
            // 0 outside the inset quad, and negative inside
            min(0.0, max(corner_center_to_point.x, corner_center_to_point.y));

        return signed_distance_to_inset_quad - corner_radius;
    }
}

// Coverage of a content mask at `point`: its rounding, antialiased, times its edge fades.
float mask_alpha(float2 point, ContentMask_ScaledPixels mask) {
  float alpha = 1.;
  if (mask.fade.top_len > 0.) {
    alpha *= saturate((point.y - mask.fade.top) / mask.fade.top_len);
  }
  if (mask.fade.bottom_len > 0.) {
    alpha *= saturate((mask.fade.bottom - point.y) / mask.fade.bottom_len);
  }
  if (mask.fade.left_len > 0.) {
    alpha *= saturate((point.x - mask.fade.left) / mask.fade.left_len);
  }
  if (mask.fade.right_len > 0.) {
    alpha *= saturate((mask.fade.right - point.x) / mask.fade.right_len);
  }
  if (mask.corner_radii.top_left == 0. && mask.corner_radii.top_right == 0. &&
      mask.corner_radii.bottom_right == 0. && mask.corner_radii.bottom_left == 0.) {
    return alpha;
  }
  return alpha * saturate(0.5 - quad_sdf(point, mask.bounds, mask.corner_radii));
}

// A standard gaussian function, used for weighting samples
float gaussian(float x, float sigma) {
  return exp(-(x * x) / (2. * sigma * sigma)) / (sqrt(2. * M_PI_F) * sigma);
}

// This approximates the error function, needed for the gaussian integral
float2 erf(float2 x) {
  float2 s = sign(x);
  float2 a = abs(x);
  float2 r1 = 1. + (0.278393 + (0.230389 + (0.000972 + 0.078108 * a) * a) * a) * a;
  float2 r2 = r1 * r1;
  return s - s / (r2 * r2);
}

float blur_along_x(float x, float y, float sigma, float corner,
                   float2 half_size) {
  float delta = min(half_size.y - corner - abs(y), 0.);
  float curved =
      half_size.x - corner + sqrt(max(0., corner * corner - delta * delta));
  float2 integral =
      0.5 + 0.5 * erf((x + float2(-curved, curved)) * (sqrt(0.5) / sigma));
  return integral.y - integral.x;
}

float4 distance_from_clip_rect(float2 unit_vertex, Bounds_ScaledPixels bounds,
                               Bounds_ScaledPixels clip_bounds) {
  float2 position =
      unit_vertex * float2(bounds.size.width, bounds.size.height) +
      float2(bounds.origin.x, bounds.origin.y);
  return float4(position.x - clip_bounds.origin.x,
                clip_bounds.origin.x + clip_bounds.size.width - position.x,
                position.y - clip_bounds.origin.y,
                clip_bounds.origin.y + clip_bounds.size.height - position.y);
}

float4 distance_from_clip_rect_transformed(float2 unit_vertex, Bounds_ScaledPixels bounds,
                               Bounds_ScaledPixels clip_bounds, TransformationMatrix transformation) {
  float2 position =
      unit_vertex * float2(bounds.size.width, bounds.size.height) +
      float2(bounds.origin.x, bounds.origin.y);
  float2 transformed_position = float2(0, 0);
  transformed_position[0] = position[0] * transformation.rotation_scale[0][0] + position[1] * transformation.rotation_scale[0][1];
  transformed_position[1] = position[0] * transformation.rotation_scale[1][0] + position[1] * transformation.rotation_scale[1][1];
  transformed_position[0] += transformation.translation[0];
  transformed_position[1] += transformation.translation[1];

  return float4(transformed_position.x - clip_bounds.origin.x,
                clip_bounds.origin.x + clip_bounds.size.width - transformed_position.x,
                transformed_position.y - clip_bounds.origin.y,
                clip_bounds.origin.y + clip_bounds.size.height - transformed_position.y);
}

float4 over(float4 below, float4 above) {
  float4 result;
  float alpha = above.a + below.a * (1.0 - above.a);
  result.rgb =
      (above.rgb * above.a + below.rgb * below.a * (1.0 - above.a)) / alpha;
  result.a = alpha;
  return result;
}

GradientColor prepare_fill_color(uint tag, uint color_space, Hsla solid,
                                     Hsla color0, Hsla color1) {
  GradientColor out;
  if (tag == 0 || tag == 2 || tag == 3 || tag == 4) {
    out.solid = hsla_to_rgba(solid);
  } else if (tag == 1) {
    out.color0 = hsla_to_rgba(color0);
    out.color1 = hsla_to_rgba(color1);

    // Prepare color space in vertex for avoid conversion
    // in fragment shader for performance reasons
    if (color_space == 1) {
      // Oklab
      out.color0 = srgb_to_oklab(out.color0);
      out.color1 = srgb_to_oklab(out.color1);
    }
  }

  return out;
}

float2x2 rotate2d(float angle) {
    float s = sin(angle);
    float c = cos(angle);
    return float2x2(c, -s, s, c);
}

// Where `position` falls between a linear gradient's stops, unclamped. Affine in `position`, so a
// vertex stage can compute it and leave the rest to interpolation.
float linear_gradient_t(Background background, float2 position, Bounds_ScaledPixels bounds) {
  // -90 degrees to match the CSS gradient angle.
  float gradient_angle = background.gradient_angle_or_pattern_height;
  float radians = (fmod(gradient_angle, 360.0) - 90.0) * (M_PI_F / 180.0);
  float2 direction = float2(cos(radians), sin(radians));

  // Expand the short side to be the same as the long side
  if (bounds.size.width > bounds.size.height) {
      direction.y *= bounds.size.height / bounds.size.width;
  } else {
      direction.x *=  bounds.size.width / bounds.size.height;
  }

  // Get the t value for the linear gradient with the color stop percentages.
  float2 half_size = float2(bounds.size.width, bounds.size.height) / 2.;
  float2 center = float2(bounds.origin.x, bounds.origin.y) + half_size;
  float2 center_to_point = position - center;
  float t = dot(center_to_point, direction) / length(direction);
  // Check the direction to determine whether to use x or y
  if (abs(direction.x) > abs(direction.y)) {
      t = (t + half_size.x) / bounds.size.width;
  } else {
      t = (t + half_size.y) / bounds.size.height;
  }

  // Adjust t based on the stop percentages
  return (t - background.colors[0].percentage)
    / (background.colors[1].percentage
    - background.colors[0].percentage);
}

// Breaks up a gradient's 8-bit steps, more in alpha, whose own are the coarser, and never in an
// opaque one's: drawn unblended, it would let the desktop through. Two of Jimenez's interleaved
// gradient noises make it triangular, in -1..1.
float4 dithered(float4 color, float2 position) {
  float2 noise = float2(dot(position, float2(0.06711056, 0.00583715)),
                        dot(position + float2(47., 17.), float2(0.00583715, 0.06711056)));
  noise = fract(52.9829189 * fract(noise));
  return color + (noise.x + noise.y - 1.) * float4(2., 2., 2., color.a < 1. ? 3. : 0.) / 255.;
}

float4 fill_color(Background background,
                      float2 position,
                      Bounds_ScaledPixels bounds,
                      float4 solid_color, float4 color0, float4 color1) {
  float4 color;

  switch (background.tag) {
    case 0:
      color = solid_color;
      break;
    case 1: {
      float t = saturate(linear_gradient_t(background, position, bounds));

      switch (background.color_space) {
        case 0:
          color = mix(color0, color1, t);
          break;
        case 1: {
          float4 oklab_color = mix(color0, color1, t);
          color = oklab_to_srgb(oklab_color);
          break;
        }
      }

      color = dithered(color, position);

      break;
    }
    case 2: {
        float gradient_angle_or_pattern_height = background.gradient_angle_or_pattern_height;
        float pattern_width = (gradient_angle_or_pattern_height / 65535.0f) / 255.0f;
        float pattern_interval = fmod(gradient_angle_or_pattern_height, 65535.0f) / 255.0f;
        float pattern_height = pattern_width + pattern_interval;
        float stripe_angle = M_PI_F / 4.0;
        float pattern_period = pattern_height * sin(stripe_angle);
        float2x2 rotation = rotate2d(stripe_angle);
        float2 relative_position = position - float2(bounds.origin.x, bounds.origin.y);
        float2 rotated_point = rotation * relative_position;
        float pattern = fmod(rotated_point.x, pattern_period);
        float distance = min(pattern, pattern_period - pattern) - pattern_period * (pattern_width / pattern_height) /  2.0f;
        color = solid_color;
        color.a *= saturate(0.5 - distance);
        break;
    }
    case 3: {
        // checkerboard
        float size = background.gradient_angle_or_pattern_height;
        float2 relative_position = position - float2(bounds.origin.x, bounds.origin.y);

        float x_index = floor(relative_position.x / size);
        float y_index = floor(relative_position.y / size);
        float should_be_colored = fmod(x_index + y_index, 2.0);

        color = solid_color;
        color.a *= saturate(should_be_colored);
        break;
    }
  }

  return color;
}

// Backdrop blur (CSS `backdrop-filter: blur()`): what is drawn so far under a shape is shrunk
// to a quarter, blurred across then down, and drawn back under the shape. All rects are
// (x, y, width, height); `dst` in the target's pixels, `uv` in the source's 0..1.
struct BackdropPass {
  float4 dst;
  float2 target;
  float2 texel;
  float4 uv;
  float4 uv_clamp;
  float2 dir;
  float2 pad;
  float4 weights0; // the centre tap, then taps 1..3 out each way
  float4 weights1; // taps 4..6
  float4 offsets0; // taps 1..4, in texels along `dir`
  float4 offsets1; // taps 5..6
  float4 shape;
  float4 radii;    // top left, top right, bottom right, bottom left
  float4 clip;
  float4 clip_radii;
};

struct BackdropVertexOutput {
  float4 position [[position]];
  float2 uv;
  float2 at;
};

vertex BackdropVertexOutput backdrop_vertex(
  uint unit_vertex_id [[vertex_id]],
  constant float2 *unit_vertices [[buffer(0)]],
  constant BackdropPass *pass [[buffer(1)]]
) {
  float2 unit = unit_vertices[unit_vertex_id];
  float2 at = pass->dst.xy + unit * pass->dst.zw;
  float2 ndc = at / pass->target * float2(2., -2.) + float2(-1., 1.);
  return BackdropVertexOutput{float4(ndc, 0., 1.), pass->uv.xy + unit * pass->uv.zw, at};
}

float2 backdrop_clamp(float2 uv, constant BackdropPass *pass) {
  return clamp(uv, pass->uv_clamp.xy, pass->uv_clamp.zw);
}

// Each tap lands between four source pixels, so four of them average a 4x4 block.
fragment float4 backdrop_down_fragment(
  BackdropVertexOutput input [[stage_in]],
  constant BackdropPass *pass [[buffer(1)]],
  texture2d<float> source [[texture(0)]]
) {
  constexpr sampler s(mag_filter::linear, min_filter::linear, address::clamp_to_edge);
  float2 d = pass->texel;
  float4 c = source.sample(s, backdrop_clamp(input.uv + float2(-d.x, -d.y), pass))
           + source.sample(s, backdrop_clamp(input.uv + float2( d.x, -d.y), pass))
           + source.sample(s, backdrop_clamp(input.uv + float2(-d.x,  d.y), pass))
           + source.sample(s, backdrop_clamp(input.uv + float2( d.x,  d.y), pass));
  return c * 0.25;
}

fragment float4 backdrop_blur_fragment(
  BackdropVertexOutput input [[stage_in]],
  constant BackdropPass *pass [[buffer(1)]],
  texture2d<float> source [[texture(0)]]
) {
  constexpr sampler s(mag_filter::linear, min_filter::linear, address::clamp_to_edge);
  float2 step = pass->dir * pass->texel;
  float4 c = source.sample(s, backdrop_clamp(input.uv, pass)) * pass->weights0.x;
  float w[6] = {pass->weights0.y, pass->weights0.z, pass->weights0.w, pass->weights1.x, pass->weights1.y, pass->weights1.z};
  float o[6] = {pass->offsets0.x, pass->offsets0.y, pass->offsets0.z, pass->offsets0.w, pass->offsets1.x, pass->offsets1.y};
  for (int i = 0; i < 6; i++) {
    float2 d = step * o[i];
    c += (source.sample(s, backdrop_clamp(input.uv + d, pass)) + source.sample(s, backdrop_clamp(input.uv - d, pass))) * w[i];
  }
  return c;
}

float backdrop_rrect_sdf(float2 p, float4 b, float4 r) {
  float2 half_size = b.zw * 0.5;
  float2 to = p - (b.xy + half_size);
  float radius = to.x < 0. ? (to.y < 0. ? r.x : r.w) : (to.y < 0. ? r.y : r.z);
  float2 q = fabs(to) - half_size + radius;
  return length(max(q, 0.)) + min(max(q.x, q.y), 0.) - radius;
}

fragment float4 backdrop_composite_fragment(
  BackdropVertexOutput input [[stage_in]],
  constant BackdropPass *pass [[buffer(1)]],
  texture2d<float> source [[texture(0)]]
) {
  constexpr sampler s(mag_filter::linear, min_filter::linear, address::clamp_to_edge);
  float4 c = source.sample(s, backdrop_clamp(input.uv, pass));
  float a = saturate(0.5 - backdrop_rrect_sdf(input.at, pass->shape, pass->radii))
          * saturate(0.5 - backdrop_rrect_sdf(input.at, pass->clip, pass->clip_radii));
  return float4(c.rgb, a);
}

fragment float4 backdrop_copy_fragment(
  BackdropVertexOutput input [[stage_in]],
  constant BackdropPass *pass [[buffer(1)]],
  texture2d<float> source [[texture(0)]]
) {
  constexpr sampler s(mag_filter::nearest, min_filter::nearest, address::clamp_to_edge);
  return source.sample(s, backdrop_clamp(input.uv, pass));
}

float glitch_hash(uint x) {
  uint v = x * 747796405u + 2891336453u;
  v = ((v >> ((v >> 28u) + 4u)) ^ v) * 277803737u;
  v = (v >> 22u) ^ v;
  return float(v) / 4294967295.0;
}

float glitch_rand(uint a, uint b) {
  return glitch_hash(a ^ (b * 2654435761u));
}

// A frame coming apart: `weights0` is (amount, seed, see-through holes). Drawn over the shape
// unblended, so a hole writes alpha 0 where the layer can carry it.
fragment float4 backdrop_glitch_fragment(
  BackdropVertexOutput input [[stage_in]],
  constant BackdropPass *pass [[buffer(1)]],
  texture2d<float> source [[texture(0)]]
) {
  constexpr sampler s(mag_filter::linear, min_filter::linear, address::clamp_to_edge);
  float amt = pass->weights0.x;
  uint seed = uint(pass->weights0.y);
  float2 p = input.at - pass->shape.xy;
  uint big = uint(max(floor(p.y / mix(70.0, 26.0, amt)), 0.0));
  uint fine = uint(max(floor(p.y / mix(14.0, 3.0, amt)), 0.0));

  float shift = 0.0;
  if (glitch_rand(big, seed) < 0.06 + 0.7 * amt) {
    shift += (glitch_rand(big, seed + 17u) - 0.5) * 2.0 * amt * 260.0;
  }
  if (glitch_rand(fine, seed + 31u) < 0.04 + 0.5 * amt * amt) {
    shift += (glitch_rand(fine, seed + 43u) - 0.5) * 2.0 * amt * 90.0;
  }
  float split = amt * (4.0 + 22.0 * glitch_rand(fine, seed + 5u));
  float2 t = pass->texel;
  float r = source.sample(s, backdrop_clamp(input.uv + float2(shift + split, 0.0) * t, pass)).r;
  float g = source.sample(s, backdrop_clamp(input.uv + float2(shift, 0.0) * t, pass)).g;
  float b = source.sample(s, backdrop_clamp(input.uv + float2(shift - split, 0.0) * t, pass)).b;
  float3 col = float3(r, g, b);

  if (glitch_rand(fine, seed + 61u) < 0.12 * amt) {
    col = col * 0.25;
  }
  if (glitch_rand(big, seed + 7u) < 0.15 * amt) {
    col = mix(col, float3(0.35, 0.99, 0.70), 0.25 + 0.4 * amt);
  }

  float2 cell = floor(p / 20.0);
  uint cid = uint(cell.x) + uint(cell.y) * 4099u;
  if (glitch_rand(cid, seed + 101u) < 0.3 * amt * amt) {
    bool lit = glitch_rand(cid, seed + 9u) > 0.6;
    col = lit ? float3(0.2, 0.9, 0.6) * glitch_rand(cid, seed + 7u) : float3(0.02, 0.03, 0.03);
  }

  float2 hcell = floor(p / float2(110.0, 16.0));
  uint hid = uint(hcell.x) + uint(hcell.y) * 8191u;
  uint hold = (hid % 2u == 0u) ? 0u : seed;
  float hole_p = clamp((amt - 0.2) * 0.95, 0.0, 0.85);
  bool hole = glitch_rand(hid, hold + 211u) < hole_p;
  hole = hole || glitch_rand(big, seed + 77u) < hole_p * 0.35;
  if (hole) {
    return pass->weights0.z > 0.5 ? float4(0.0) : float4(0.0, 0.0, 0.0, 1.0);
  }
  return float4(col, 1.0);
}

// A decoder's 4:2:0 picture converted into an atlas tile with the CPU converter's own taps and
// integer maths (yuv.rs), so each texel is the byte it would have uploaded.
struct YuvFill {
  int4 dst;      // the padded tile: origin, size
  float2 target; // the atlas texture's size
  int2 out;      // the picture's size in the tile
  int4 m;        // y, crv, cgu, cgv at 2^12
  int cbu;
  int y_off;
  uint ten;
  uint pad;
};

struct YuvFillVertexOutput {
  float4 position [[position]];
};

vertex YuvFillVertexOutput yuv_fill_vertex(
  uint unit_vertex_id [[vertex_id]],
  constant float2 *unit_vertices [[buffer(0)]],
  constant YuvFill *fill [[buffer(1)]]
) {
  float2 unit = unit_vertices[unit_vertex_id];
  float2 at = float2(fill->dst.xy) + unit * float2(fill->dst.zw);
  float2 ndc = at / fill->target * float2(2., -2.) + float2(-1., 1.);
  return YuvFillVertexOutput{float4(ndc, 0., 1.)};
}

int yuv_sample(float v, uint ten) {
  return ten != 0 ? int(rint(v * 65535.)) >> 6 : int(rint(v * 255.)) << 2;
}

fragment float4 yuv_fill_fragment(
  YuvFillVertexOutput input [[stage_in]],
  constant YuvFill *fill [[buffer(1)]],
  constant uint4 *cols [[buffer(2)]],
  constant uint4 *rows [[buffer(3)]],
  texture2d<float, access::read> luma [[texture(0)]],
  texture2d<float, access::read> chroma [[texture(1)]]
) {
  // The border repeats the nearest edge texel, as an uploaded tile's does.
  int2 t = clamp(int2(floor(input.position.xy)) - fill->dst.xy - 1, int2(0), fill->out - 1);
  uint4 c = cols[t.x];
  uint4 r = rows[t.y];
  int xf = int(c.z), yf = int(r.z);
  int top = yuv_sample(luma.read(uint2(c.x, r.x)).r, fill->ten) * (256 - xf) +
            yuv_sample(luma.read(uint2(c.y, r.x)).r, fill->ten) * xf;
  int bot = yuv_sample(luma.read(uint2(c.x, r.y)).r, fill->ten) * (256 - xf) +
            yuv_sample(luma.read(uint2(c.y, r.y)).r, fill->ten) * xf;
  int y = (top * (256 - yf) + bot * yf) >> 16;
  float2 uv = chroma.read(uint2(c.w, r.w)).rg;
  int u = yuv_sample(uv.x, fill->ten) - 512;
  int v = yuv_sample(uv.y, fill->ten) - 512;
  int yv = (y - fill->y_off) * fill->m.x;
  int red = clamp((yv + fill->m.y * v) >> 14, 0, 255);
  int green = clamp((yv - fill->m.z * u - fill->m.w * v) >> 14, 0, 255);
  int blue = clamp((yv + fill->cbu * u) >> 14, 0, 255);
  return float4(float(red), float(green), float(blue), 255.) / 255.;
}
