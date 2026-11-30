// The ground: its own colour with the grain of what it is made of laid over it, lit by the
// sun, the sky and the ground round it, shadowed, and faded into the haze with distance;
// and where it meets the sea, the foam that lies from the water's edge up to where the lap
// has run, the sand it leaves dark and the net of light on the seabed, as
// ground-material.js draws them.
// `Frame`, `frame`, `haze_at` and the shadow maps come from scene/frame.wgsl,
// `lit_and_hazed` from scene/glossy.wgsl (the one lighting function, which the water is lit
// by too) and `sea` with its textures, `painted_at` and `sea_surface_at` from
// water/sea.wgsl, which shader_source.rs puts ahead of this; the constants in capitals are
// written by sea_constants.rs, shore_constants.rs, grain/grain_constants.rs and
// ground_glow.rs.
// Locations 0-3 must match TerrainVertex::ATTRIBUTES in terrain_vertex.rs; location 4 must
// match OFFSET_ATTRIBUTES in terrain_renderer/pipelines.rs. Group 2 must match GrainGroup
// in grain/grain_group.rs.

// The grass's grain (r), how fast it lightens toward the next texel across (g) and down
// (b) the map as it was painted, each stored from SLOPE_ZERO at SLOPE_GAIN times its size,
// and the sand's grain (a): grain/detail_map.rs. One lookup gives all four.
@group(2) @binding(0) var detail_map: texture_2d<f32>;
// The grain of rock and of soil: gray maps the ground's colour is multiplied by. All
// three maps are read through `sea_sampler` of water/sea.wgsl.
@group(2) @binding(1) var rock_grain: texture_2d<f32>;
@group(2) @binding(2) var soil_grain: texture_2d<f32>;

struct VertexInput {
  // Meters from the chunk's north-west corner at sea level.
  @location(0) position: vec3<f32>,
  @location(1) normal: vec3<f32>,
  // Linear colour of the ground.
  @location(2) color: vec3<f32>,
  // x, y, z: how much of the ground is rock, sand and soil, 0-1 each, the rest being
  // grass. w: how strongly it glows with heat, 0-1.
  @location(3) surface: vec4<f32>,
  // Per chunk: where its north-west corner is relative to the camera's place on the map.
  @location(4) chunk_offset: vec3<f32>,
}

struct VertexOutput {
  @builtin(position) clip_position: vec4<f32>,
  @location(0) normal: vec3<f32>,
  @location(1) color: vec3<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(2) position: vec3<f32>,
  @location(3) surface: vec4<f32>,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
  var out: VertexOutput;
  out.position = in.position + in.chunk_offset;
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  out.normal = in.normal;
  out.color = in.color;
  out.surface = in.surface;
  return out;
}

// How a point of the ground changes from one pixel to the next: `across` to the pixel on
// the right, `down` to the one below. Worked out once, outside any branch.
struct Steps {
  // The point itself, relative to the camera's place on the map, in meters.
  across: vec3<f32>,
  down: vec3<f32>,
}

// The ground's normal as the grass's grain tilts it: three.js's bump map (`BumpMapNode`,
// after Mikkelsen, "Bump Mapping Unparametrized Surfaces on the GPU"), which
// ground-material.js gives the whole ground. `shape` is the unit normal of the ground's own
// shape, `steps` how the point changes from pixel to pixel, and `rise` how much lighter the
// grain is one pixel to the right (x) and one pixel up the picture (y) than here
// (`rise_of`). three.js counts up the picture where the GPU counts down it, hence the
// signs.
fn bumped(shape: vec3<f32>, steps: Steps, rise: vec2<f32>) -> vec3<f32> {
  let along = normalize(steps.across);
  let upward = normalize(-steps.down);
  let first = cross(upward, shape);
  let second = cross(shape, along);
  // How squarely the surface is seen; below 0 would be its back, which is never drawn.
  let seen = dot(along, first);
  let slope = sign(seen) * (rise.x * first + rise.y * second) * BUMP_SCALE;

  return normalize(abs(seen) * shape - slope);
}

// How much lighter the grass's grain is one pixel to the right (x) and one pixel up the
// picture (y) than here, for `bumped`. `detail` is what `detail_map` holds here and
// `footprint` how the place on the map changes from pixel to pixel. three.js reads the
// grain twice more to find the two; here they come from the slopes the map holds, so from
// the one lookup. The map's rows run north as they go down it (`as_painted`).
fn rise_of(detail: vec4<f32>, footprint: Footprint) -> vec2<f32> {
  let slope = (detail.gb - SLOPE_ZERO) / SLOPE_GAIN;
  let turned = vec2<f32>(1.0, -1.0);

  return vec2<f32>(
    dot(slope, footprint.across / DETAIL_TEXEL * turned),
    dot(slope, -footprint.down / DETAIL_TEXEL * turned),
  );
}

// The rock's grain at a point: laid on from the east, from above and from the south, and
// blended by which way the surface faces, so that a cliff shows level strata instead of a
// map smeared down it from above. As ground-material.js lays it. `place` is the point on the map, in meters east and south, and `height` how
// high it stands, in meters; `footprint` and `climb` are how the place and the height
// change from pixel to pixel (`climb.x` across, `climb.y` down); `normal` is the unit
// normal the light sees.
fn rock_at(place: vec2<f32>, height: f32, footprint: Footprint, climb: vec2<f32>, normal: vec3<f32>) -> f32 {
  let facing = normalize(abs(normal));
  let shares = facing / (facing.x + facing.y + facing.z);
  // Seen from the east: south across the map, height up it, as from the south east is
  // across and height up, so the strata, which run across the map, lie level on a cliff
  // facing east or west as on one facing south. three.js's `triplanarTextures` lays this
  // side as height across and south up, which stood a west-facing cliff's strata on end.
  var from_east: Footprint;
  from_east.across = vec2<f32>(footprint.across.y, climb.x);
  from_east.down = vec2<f32>(footprint.down.y, climb.y);
  // From above: south across the map, east up it.
  var from_above: Footprint;
  from_above.across = footprint.across.yx;
  from_above.down = footprint.down.yx;
  // From the south: east across the map, height up it.
  var from_south: Footprint;
  from_south.across = vec2<f32>(footprint.across.x, climb.x);
  from_south.down = vec2<f32>(footprint.down.x, climb.y);
  let none = vec2<f32>(0.0);

  return painted_at(rock_grain, vec2<f32>(place.y, height), from_east, ROCK_SPAN.zy, none).r * shares.x
    + painted_at(rock_grain, place.yx, from_above, ROCK_SPAN.zx, none).r * shares.y
    + painted_at(rock_grain, vec2<f32>(place.x, height), from_south, ROCK_SPAN.xy, none).r * shares.z;
}

// What the ground's colour is multiplied by for the grain of what it is made of: each of
// rock, sand and soil by its share, and the grass's grain for the rest. `surface` holds the
// shares, `detail` is what `detail_map` holds here (the grass's grain and the sand's) and
// `rock` the rock's grain; the soil's is read here, and only where there is soil.
fn grain_at(surface: vec4<f32>, detail: vec4<f32>, rock: f32, place: vec2<f32>, footprint: Footprint) -> f32 {
  let grass = max(1.0 - surface.x - surface.y - surface.z, 0.0);
  var grain = detail.r * grass + rock * surface.x + detail.a * surface.y;

  if surface.z > 0.0 {
    grain += painted_at(soil_grain, place, footprint, DETAIL_SPAN, vec2<f32>(0.0)).r * surface.z;
  }

  return grain;
}

// How much foam lies on a point of the beach, 0-1: `foam_at` of rules::shore. `dry` is how
// far the ground stands above the sea's surface as it is drawn there, in meters, `lap` how
// far above the surface the water's thin edge has run and `grain` the ground's grain.
fn foam_at(dry: f32, lap: f32, grain: f32) -> f32 {
  let thick = 1.0 - clamp(dry / lap, 0.0, 1.0) + (grain - FOAM_BREAKS_MEAN) * FOAM_BREAKS_GAIN;

  return smoothstep(FOAM_SHOWS.x, FOAM_SHOWS.y, thick)
    * (1.0 - smoothstep(FOAM_EDGE.x, FOAM_EDGE.y, -dry));
}

// The ground's colour at a point with the shore's marks on it. `color` is the ground's own
// colour and `soil` how much of it is soil; `place` is the point on the map, in meters east
// and south, with its footprint, and `above` how far it stands above mean sea level, in
// meters. A texture is only read, and the sea's surface only asked for, where what it
// gives can show: the grain in the foam, the net of light on the bed of the shallows. Most
// of the ground is neither.
fn shore(color: vec3<f32>, soil: f32, place: vec2<f32>, footprint: Footprint, above: f32) -> vec3<f32> {
  // The sand stays dark up to where high water reaches.
  let damp = (1.0 - smoothstep(DAMP_RANGE.x + TIDE_REACH, DAMP_RANGE.y + TIDE_REACH, above))
    * DAMP_STRENGTH;
  var foam = 0.0;

  // The sea laps at the shore: foam lies from where the drawn surface meets the ground, at
  // this place and moment, up to where the thin edge of the water has run. Only ground near
  // enough the sea's level for the surface ever to reach is asked where the surface is.
  if above > FOAM_HEIGHTS.x && above < FOAM_HEIGHTS.y {
    let lap = sin(sea.state.y + place.x * LAP_WAVE.x + place.y * LAP_WAVE.y) * LAP_REACH + LAP_MEAN;
    // How far the ground stands above the water's surface here: below 0 it is under it.
    let dry = above - sea_surface_at(place);

    if dry > -FOAM_EDGE.y && dry < lap {
      // The foam is torn into patches by the ground's grain, read large. It does not
      // gather on soil.
      let grain = painted_at(ground_grain, place, footprint, FOAM_BREAKS_SPAN, vec2<f32>(0.0)).r;

      foam = foam_at(dry, lap, grain) * (1.0 - soil);
    }
  }

  // Under the sea, sunlight bent by the waves plays over the bed in a moving net of bright
  // lines: where two drifting copies of one map agree. It is strongest in the shallows and
  // gone again in the deeps.
  let below = -above;
  let lit_depth = smoothstep(CAUSTIC_SHALLOWS.x, CAUSTIC_SHALLOWS.y, below)
    * (1.0 - smoothstep(CAUSTIC_DEPTHS.x, CAUSTIC_DEPTHS.y, below));
  var net = 0.0;

  if lit_depth > 0.0 {
    let first = painted_at(floe_map, place, footprint, CAUSTIC_SPANS[0], sea.caustic_drift.xy).r;
    let second = painted_at(floe_map, place, footprint, CAUSTIC_SPANS[1], sea.caustic_drift.zw).r;

    net = (1.0 - smoothstep(0.0, CAUSTIC_LINE, abs(first - second))) * lit_depth;
  }

  return mix(
    color * (1.0 - damp) * (1.0 + CAUSTIC_STRENGTH * net),
    FOAM_COLOR,
    foam * FOAM_STRENGTH,
  );
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
  let place = frame.place.xy + in.position.xz;
  let footprint = footprint_of(place);
  var steps: Steps;
  steps.across = dpdx(in.position);
  steps.down = dpdy(in.position);
  let shape = normalize(in.normal);
  let edge_roughness = edge_roughness_of(shape);
  let haze = haze_at(in.position);

  // What the haze has wholly hidden is the haze's own colour: no grain is read for it. Most
  // of the ground that is drawn lies out there, in slivers a fraction of a pixel deep.
  if haze >= 1.0 {
    return vec4<f32>(frame.haze_color.rgb, 1.0);
  }

  let detail = painted_at(detail_map, place, footprint, DETAIL_SPAN, vec2<f32>(0.0));
  let normal = bumped(shape, steps, rise_of(detail, footprint));
  var rock = 0.0;

  if in.surface.x > 0.0 {
    rock = rock_at(place, in.position.y, footprint, vec2<f32>(steps.across.y, steps.down.y), normal);
  }

  // Rain darkens the ground and gives it a sheen (rules::wet_ground), as ground-material.js
  // darkens its colour before the shore's marks are laid on.
  let wet = wetness();
  let color = shore(
    in.color * grain_at(in.surface, detail, rock, place, footprint) * (1.0 - WET_DARKER * wet),
    in.surface.z,
    place,
    footprint,
    in.position.y - SEA_LEVEL_METERS,
  );
  let roughness = GROUND_ROUGHNESS - WET_SMOOTHER * wet;
  let lit = lit_and_hazed(color, roughness, edge_roughness, in.position, normal, shape);

  // Molten ground gives off its own light, which the haze hides as it hides the rest.
  return vec4<f32>(lit + GROUND_GLOW * in.surface.w * (1.0 - haze), 1.0);
}
