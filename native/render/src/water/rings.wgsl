// The rings that spread over the water: bands of light added to the picture, fading as
// they grow, each corner set on the sea's surface where it is drawn at that place and
// moment, so a ring lies in the water at any tide and over any swell. Mirrors the material
// of ripples.js. scene/frame.wgsl and water/sea.wgsl are put ahead of this by
// shader_source.rs, and the constants in capitals by sea_constants.rs and
// water_constants.rs.

struct RingInput {
  // A corner of the band of radius 1: east and south of the ring's middle.
  @location(0) corner: vec2<f32>,
  // Per ring: its middle relative to the camera's place on the map, in meters east and
  // south. Locations 1-3 must match RingInstance::ATTRIBUTES in ring_instance.rs.
  @location(1) center: vec2<f32>,
  // Per ring: its outer radius, in meters.
  @location(2) radius: f32,
  // Per ring: what it adds to each colour of the picture.
  @location(3) glow: f32,
}

struct RingOutput {
  @builtin(position) clip_position: vec4<f32>,
  @location(0) glow: f32,
  // Where the point is, relative to the camera's place on the map.
  @location(1) position: vec3<f32>,
}

@vertex
fn vs_main(in: RingInput) -> RingOutput {
  let level = in.center + in.corner * in.radius;
  // The corner's height is the surface's at its own place, and a little over.
  let height = SEA_LEVEL_METERS + sea_surface_at(frame.place.xy + level) + RING_LIFT;
  let position = vec3<f32>(level.x, height, level.y);
  var out: RingOutput;
  out.clip_position = frame.view_projection * vec4<f32>(position, 1.0);
  out.glow = in.glow;
  out.position = position;
  return out;
}

@fragment
fn fs_main(in: RingOutput) -> @location(0) vec4<f32> {
  // A ring is light added to what is there, so what the haze hides of it is simply not
  // added: it fades to nothing with distance, never to the haze's colour.
  let haze = haze_at(in.position);

  return vec4<f32>(vec3<f32>(in.glow * (1.0 - haze)), 1.0);
}
