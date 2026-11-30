// What every shader of the picture is told each frame. Put ahead of each shader's own text by
// shader_source.rs. The fields and their order must match FrameValues in frame_uniform.rs and
// ShadowValues in shadow/shadow_maps.rs. SHADOW_MAPS is written ahead of this text from
// ShadowMaps::wgsl_constants.

struct Frame {
  // Takes a point given relative to the camera's place on the map to clip space.
  view_projection: mat4x4<f32>,
  // xyz: unit vector to the right of the view. w is unused.
  camera_right: vec4<f32>,
  // xyz: unit vector toward the top of the picture. w is unused.
  camera_up: vec4<f32>,
  // xyz: unit vector along the view. w is unused.
  camera_forward: vec4<f32>,
  // xyz: where the camera is, relative to its own place on the map: 0, its height, 0.
  camera_position: vec4<f32>,
  // xy: the camera's place on the map, in meters east and south of its north-west corner,
  // within the map. A point `p` given relative to the camera's place is at `place.xy +
  // p.xz` on the map, or a whole number of maps from there. z: the seconds flames flicker
  // by, counting round every FLAME_CLOCK_SECONDS. w is unused.
  place: vec4<f32>,
  // x, y: tangents of half the angles the view spans across and up and down. z: nearest
  // distance that is drawn, in meters. w: how many of the screen's pixels one of the
  // picture's spans along each side, 1 or more (`Scene::set_render_scale`).
  lens: vec4<f32>,
  // xyz: unit vector from the ground toward the sun, or the moon at night. w is unused.
  sun_direction: vec4<f32>,
  // rgb: what a matt white surface facing the sun sends back of its light. a is unused.
  sun_light: vec4<f32>,
  // rgb: the same for the sky's light, on a surface that faces up. a is unused.
  sky_light: vec4<f32>,
  // rgb: the same for the light off the ground, on a surface that faces down. a is unused.
  ground_light: vec4<f32>,
  // rgb: the colour the distance fades to: the air's haze, or the sea's colour seen from
  // under it. a is unused.
  haze_color: vec4<f32>,
  // x, y: where the haze begins and where it is complete, in meters from the eye in any
  // direction. z, w: where soft shadow begins to fade and where it is gone, likewise.
  haze_range: vec4<f32>,
  // xy: the picture's width and height, in pixels. zw: those of the smaller picture soft
  // shadow is worked out in.
  viewport: vec4<f32>,
  // The wind as leaves feel it. x: where the slow heave of whole crowns is in its wave, in
  // radians. y: the same for the quick flutter of each cluster. z: how hard the wind
  // blows, 0-1. w is unused.
  wind: vec4<f32>,
  // The wind as grass feels it: where its quick gust (x) and its slow one (y) are in their
  // waves, in radians. zw are unused.
  gusts: vec4<f32>,
  // rgb: the colour of window glass at this hour. a: how strongly a lit window glows.
  lamp: vec4<f32>,
  // xy: where the camera's place lies in the cloud map, as a lookup across and down it as
  // it is stored (weather/cloud_map_place.rs). zw: how far one meter east and one meter
  // south move a lookup across and down it.
  cloud_place: vec4<f32>,
  // x: how thick cloud must be to show, 0-1. y: how thick for its shadow to be full. z: the
  // share of the sun a full shadow takes. w: the height of the cloud layer, in meters.
  cloud_shade: vec4<f32>,
  // xy: how far a cloud's shadow falls east and south of the point right under the cloud,
  // in meters for each meter the cloud is above the point that it shades. z: how wet the
  // ground is, 0 dry to 1 soaked. w: how much daylight there is, 0-1.
  cloud_reach: vec4<f32>,
  // x: how many of `lamps` shine this frame, y: how many of `rooms` are lit. z: where the
  // lamps out of doors begin in `lamps`, w: how many there are.
  lights: vec4<u32>,
}

struct Shadows {
  // For each shadow map: takes a point given relative to the camera's place on the map to
  // the map: x and y run 0 to 1 across and down it, z is the depth it was drawn at.
  to_map: array<mat4x4<f32>, SHADOW_MAPS>,
  // For each shadow map: the side of one texel, in meters.
  texel_meters: vec4<f32>,
}

// One lamp (scene/light_list.rs, GpuLamp).
struct Lamp {
  // xyz: where it is, relative to the camera's place on the map. w: its reach, meters.
  at_reach: vec4<f32>,
  // rgb: what a matt white surface facing it one meter off sends back before it falls off.
  // w: the power its light falls off by.
  light_decay: vec4<f32>,
  // x: the room it lights, or -1 out of doors. y: the radius of its source, in meters.
  // z, w: the width and height of its flame, in meters, 0 for none.
  room: vec4<f32>,
  // xyz: the way it shines, for a light that shines one way. w: 1 for such a light, 0 for
  // one that shines all round.
  facing: vec4<f32>,
}

// The inside of one room (GpuRoom).
struct Room {
  // xyz: its middle, relative to the camera's place on the map. w: where its lamps begin.
  middle: vec4<f32>,
  // xy: its own width's direction, east and south; zw: its own depth's.
  axes: vec4<f32>,
  // xyz: half its width, height and depth, in meters. w: how many lamps it has.
  half: vec4<f32>,
  // x: how thick its walls are, in meters. y: how much of its full light all round it has,
  // 0-1. zw are unused.
  wall: vec4<f32>,
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<uniform> shadows: Shadows;
@group(0) @binding(2) var shadow_maps: texture_depth_2d_array;
@group(0) @binding(3) var shadow_sampler: sampler_comparison;
// What a surface with a sheen mirrors, by its roughness across and by the cosine of the
// angle it faces the eye at down (scene/dfg_table.rs); scene/glossy.wgsl reads it.
@group(0) @binding(4) var mirror_shares: texture_2d<f32>;
@group(0) @binding(5) var mirror_sampler: sampler;
// The cloud map: mottling in rgb, thickness in a, repeating both ways
// (weather/cloud_map.rs). The cloud layer and every cloud's shadow read it, so a shadow
// lies under the cloud that casts it.
@group(0) @binding(6) var cloud_map: texture_2d<f32>;
@group(0) @binding(7) var cloud_sampler: sampler;
// The frame's lamps and rooms, the nearest to the camera first (scene/light_list.rs).
@group(0) @binding(8) var<storage, read> lamps: array<Lamp>;
@group(0) @binding(9) var<storage, read> rooms: array<Room>;

// How wet rain has left the ground, 0 dry to 1 soaked (rules::wet_ground).
fn wetness() -> f32 {
  return frame.cloud_reach.z;
}

// Where in the cloud map the cloud over `level` lies: a point given east and south of the
// camera's place on the map, in meters.
fn cloud_map_at(level: vec2<f32>) -> vec2<f32> {
  return frame.cloud_place.xy + level * frame.cloud_place.zw;
}

// How much of a point the haze hides: 0 for none of it, 1 where it is lost in the haze.
// `position` is relative to the camera's place on the map. The haze is measured by how far
// the point is from the eye, whichever way the eye looks: the ground is built out to a
// distance round the camera (ChunkGrid::view_tiles), so the haze must be complete by a
// distance round it too. Measured by how far ahead of the camera the point is, as three.js
// measures its own fog, a point toward a corner of the picture is hazed less than one as
// far off in the middle, and the ground's far edge shows there. Everything that fades into
// the haze asks this one function; main.js gives the browser version's fog the same measure.
fn haze_at(position: vec3<f32>) -> f32 {
  return smoothstep(
    frame.haze_range.x,
    frame.haze_range.y,
    distance(position, frame.camera_position.xyz),
  );
}
