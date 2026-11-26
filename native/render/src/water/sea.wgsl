// What the shaders of the water, of the shore and of the rings are told of the sea each
// frame, the three painted textures they read, and where the sea's surface stands at a
// place. Put after scene/frame.wgsl by shader_source.rs. The fields and their order must
// match SeaValues in sea_values.rs; the constants in capitals are written ahead of this text
// by sea_constants.rs, each from its constant in `rules`.

struct Sea {
  // x: how far the tide stands above mean sea level, in meters. y: how far the lapping at
  // the shore has run, in radians. z: how strongly the small waves tilt the surface.
  // w: how rough the open water is to light, 0-1.
  state: vec4<f32>,
  // xyz: how far each of the swell's three waves has run, in radians. w is unused.
  swell_phase: vec4<f32>,
  // xy: what is added to a place's position in the small-wave pattern, in repeats across
  // and up the pattern as three.js counts them. zw: where the middle of the drawn surface
  // is relative to the camera's place on the map, in meters east and south.
  waves: vec4<f32>,
  // How far the two patterns of the seabed's net of light have drifted, in repeats:
  // xy the first, east and south; zw the second.
  caustic_drift: vec4<f32>,
  // rgb: the sky's colour, which the water takes when it is seen at a glance. a is unused.
  sky: vec4<f32>,
}

@group(1) @binding(0) var<uniform> sea: Sea;
// The tilt of the small waves: a normal in the surface's own frame, each part stored as
// half of one more than it.
@group(1) @binding(1) var wave_normals: texture_2d<f32>;
// The map of broken patches by which the sea ice breaks into floes and from which the
// seabed's net of light is made.
@group(1) @binding(2) var floe_map: texture_2d<f32>;
// The ground's grain, by which the foam line is broken up.
@group(1) @binding(3) var ground_grain: texture_2d<f32>;
// Repeats each texture without end and blends between its texels and its smaller copies.
@group(1) @binding(4) var sea_sampler: sampler;

// How far the sea has frozen over at a place `south` meters down the map: 0 for none, 1
// where the pack is solid. `ice_cover` of rules::sea_ice.
fn ice_cover(south: f32) -> f32 {
  let latitude = abs(fract(south / MAP_METERS.y) - EQUATOR) * LATITUDE_SPAN;

  return smoothstep(ICE_FROM, ICE_FULL, latitude);
}

// How far the sea's surface stands above mean sea level at a place on the map, in meters:
// the tide with the swell riding on it, both dying away as the sea freezes over. Ice lies
// still. `sea_rise_at` of rules::water_surface. The water's surface is lifted by this at
// each corner of its grid.
fn sea_rise_at(place: vec2<f32>) -> f32 {
  var swell = 0.0;

  for (var wave = 0; wave < SWELL_WAVES_COUNT; wave++) {
    // x and y: the wave's wave numbers east and south. z: its share of the swell.
    let run = SWELL_WAVES[wave];

    swell += run.z * sin(place.x * run.x + place.y * run.y + sea.swell_phase[wave]);
  }

  return (swell * SWELL_HEIGHT + sea.state.x) * (1.0 - ice_cover(place.y));
}

// How far the sea's surface stands above mean sea level at a place on the map as it is
// drawn, in meters: `sea_rise_at` at the corners of the grid's cell the place is in, and
// straight between them across each of the cell's two triangles, cut from its south-west
// corner to its north-east as water_mesh.rs cuts it. `sea_surface_at` of
// rules::water_surface. Whatever sits in the surface that is seen asks this: between
// corners the mesh stands centimeters off `sea_rise_at`.
fn sea_surface_at(place: vec2<f32>) -> f32 {
  let cells = place / WATER_CELL;
  let corner = floor(cells);
  // How far into its cell the place is, 0-1 east and south.
  let within = cells - corner;
  let north_east = sea_rise_at((corner + vec2<f32>(1.0, 0.0)) * WATER_CELL);
  let south_west = sea_rise_at((corner + vec2<f32>(0.0, 1.0)) * WATER_CELL);

  // The north-west triangle of the cell, then the south-east one.
  if within.x + within.y <= 1.0 {
    let north_west = sea_rise_at(corner * WATER_CELL);

    return north_west + (north_east - north_west) * within.x + (south_west - north_west) * within.y;
  }

  let south_east = sea_rise_at((corner + vec2<f32>(1.0, 1.0)) * WATER_CELL);

  return south_east + (south_west - south_east) * (1.0 - within.x)
    + (north_east - south_east) * (1.0 - within.y);
}

// How a place on the map changes from one pixel to the next: across the picture and down
// it. A lookup that is only made where it can show (a floe's map away from the poles
// would not) is given these, since inside a branch a lookup cannot work them out itself.
struct Footprint {
  across: vec2<f32>,
  down: vec2<f32>,
}

// The footprint of `place`. Call it outside any branch.
fn footprint_of(place: vec2<f32>) -> Footprint {
  var out: Footprint;
  out.across = dpdx(place);
  out.down = dpdy(place);
  return out;
}

// What three.js reads of a painted texture at `place / span + drift`, where `place` is a
// place on the map whose footprint is `footprint`, `span` the size of one repeat of the
// pattern east and south, in meters, and `drift` what is added, in repeats. The same
// answer as a plain lookup at that point, at the same sharpness, and safe inside a branch.
fn painted_at(
  map: texture_2d<f32>,
  place: vec2<f32>,
  footprint: Footprint,
  span: vec2<f32>,
  drift: vec2<f32>,
) -> vec4<f32> {
  // Turned over as `as_painted` turns the point, so the footprint's southward part is too.
  let turned = vec2<f32>(1.0, -1.0);

  return textureSampleGrad(
    map,
    sea_sampler,
    as_painted(place / span + drift),
    footprint.across / span * turned,
    footprint.down / span * turned,
  );
}

// Where a lookup that three.js makes at `at` reads the texture as it was painted. The
// browser version's painted textures are stored upside down (`flipY`), so its lookup at
// (u, v) reads what was painted at (u, 1 - v); the textures here are stored as painted.
fn as_painted(at: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(at.x, 1.0 - at.y);
}
