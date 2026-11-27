// Things on the land: copies of models, lit by the one lighting function, shadowed, hazed
// like the ground, swaying in the wind, and dissolving from one level of detail to the
// next. `Frame` and the shadow maps come from scene/frame.wgsl, `lit_and_hazed` from
// scene/glossy.wgsl, the placing and the wind from things_shared.wgsl; the constants in
// capitals are written from things_constants.rs.

struct VertexOutput {
  @builtin(position) clip_position: vec4<f32>,
  @location(0) normal: vec3<f32>,
  @location(1) color: vec3<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(2) position: vec3<f32>,
  // What the surface is made of.
  @location(4) @interpolate(flat) surface: u32,
  // How much of the copy shows: ThingInstance::fade, with the fading of a thing only a
  // few pixels wide worked in.
  @location(5) @interpolate(flat) fade: f32,
  // Where the point is on the model, in meters from its origin before the copy is turned:
  // what the surface's grain is laid on by.
  @location(6) local: vec3<f32>,
  // The copy's turn, as ThingInstance stores it.
  @location(7) @interpolate(flat) turn: vec3<f32>,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
  var out: VertexOutput;
  out.position = corner_place(in, frame.place.xy, frame.wind);
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  // The normal as the model has it: the grain is laid on by it, and it is turned with the
  // copy only once the grain has dented it.
  out.normal = in.normal_wind.xyz;
  out.local = in.position * in.place_scale.w;
  out.turn = in.turn_fade.xyz;
  out.surface = in.surface.x;
  out.color = corner_color(in) * select(in.tint_phase.rgb, in.leaf_size.rgb, out.surface == SURFACE_LEAF);

  // How wide the whole thing is on screen, in pixels: it thins out below a few.
  let distance = max(length(in.place_scale.xyz - frame.camera_position.xyz), frame.lens.z);
  let pixels = in.leaf_size.a * frame.viewport.y / (2.0 * frame.lens.y * distance);
  let whole = smoothstep(GONE_BELOW_PIXELS, WHOLE_FROM_PIXELS, pixels);

  // A level fading out (below 0) keeps to the pixels the other leaves, so the two shares
  // are not mixed: whichever is the smaller share shows.
  out.fade = select(min(in.turn_fade.w, whole), in.turn_fade.w, in.turn_fade.w < 0.0 || whole >= 1.0);

  // Nothing of it shows: the corner is put where no triangle is drawn.
  if whole <= 0.0 {
    out.clip_position = vec4<f32>(0.0, 0.0, -1.0, 1.0);
  }

  return out;
}

// A number from 0 to 1 that differs from each pixel to the next with no pattern the eye
// follows: interleaved gradient noise (Jimenez, "Next Generation Post Processing in Call
// of Duty: Advanced Warfare", 2014), the same the output pass dithers by.
fn pixel_noise(pixel: vec2<f32>) -> f32 {
  return fract(DITHER_SPREAD * fract(dot(pixel, DITHER_WEAVE)));
}

// The colour of a point of a thing: its own colour under its surface's grain, lit,
// shadowed and hazed. `front` is whether the triangle is seen from its outer side; `dx`
// and `dy` are how `in.local` changes to the next pixel right and down.
fn shaded(in: VertexOutput, front: bool, dx: vec3<f32>, dy: vec3<f32>) -> vec4<f32> {
  // A sheet is seen from both sides, and is lit on the side that is looked at. A leaf is
  // the exception: its normal is not its own face's but leans out of its crown
  // (models/src/prop/tree/foliage.rs), so that the crown is lit as one round mass, and it
  // is the same seen from either side.
  let leaf = in.surface == SURFACE_LEAF;
  var normal = normalize(in.normal) * select(-1.0, 1.0, front || leaf);
  let roughness = SURFACE_ROUGHNESS[min(in.surface, u32(SURFACE_ROUGHNESS_COUNT) - 1u)];
  var color = in.color;
  var glow = vec3<f32>(0.0);
  let haze = haze_at(in.position);

  // The grain shows only where the surface has one and the haze has not hidden it; where
  // a whole repeat of it falls inside one pixel it is its own mean gray.
  if SURFACE_HAS_GRAIN[min(in.surface, u32(SURFACE_HAS_GRAIN_COUNT) - 1u)] > 0.5 && haze < 1.0 {
    let grain = grain_of(in.surface, in.local, normal, dx, dy);

    color *= grain.gray;

    // The relief leans the normal against the slope, along the surface only. A leaf's
    // normal is its crown's and takes none.
    if !leaf {
      normal = normalize(normal - (grain.slope - normal * dot(grain.slope, normal)));
    }
  }

  let outward = turned(in.turn, normal);
  var rough = roughness;

  // Rain darkens a roof and gives it a sheen as it does the ground (rules::wet_ground), as
  // far as the roof faces the sky. Only roofs: stone flags are laid both in the street and
  // on the floors under the roofs, and nothing here tells the two apart.
  if in.surface == SURFACE_TILE {
    let wet = wetness() * max(outward.y, 0.0);

    color *= 1.0 - WET_DARKER * wet;
    rough -= WET_SMOOTHER * wet;
  }

  if in.surface == SURFACE_LIT_GLASS {
    // A window with a lamp behind it: dark glass by day, warm light after dark.
    color = frame.lamp.rgb;
    glow = FLAME_COLOR * frame.lamp.a;
  } else if in.surface == SURFACE_GLASS {
    color = frame.lamp.rgb;
  } else if in.surface == SURFACE_GLOW {
    // What gives its own light is as bright as it is painted, whatever falls on it.
    glow = in.color;
    color = vec3<f32>(0.0);
  }

  let lit = lit_and_hazed(
    color,
    rough,
    edge_roughness_of(outward),
    in.position,
    outward,
    outward,
  );

  return vec4<f32>(lit + glow * (1.0 - haze), 1.0);
}

// A thing that shows whole. Nothing is left out here, so the GPU can tell which of its
// pixels are hidden before any is shaded: in a forest most are.
@fragment
fn fs_whole(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
  return shaded(in, front, dpdx(in.local), dpdy(in.local));
}

// A thing changing level, or only a few pixels wide, which shows on a share of its
// pixels: the level fading in on those under its share, the one fading out on the rest.
@fragment
fn fs_fading(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
  // Taken before any pixel is left out, while every pixel still has its neighbours.
  let dx = dpdx(in.local);
  let dy = dpdy(in.local);

  if in.fade < 1.0 {
    let noise = pixel_noise(in.clip_position.xy);

    if (in.fade >= 0.0 && noise >= in.fade) || (in.fade < 0.0 && noise < 1.0 + in.fade) {
      discard;
    }
  }

  return shaded(in, front, dx, dy);
}
