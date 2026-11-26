// Ground cover: copies of a clump of blades or a stand of flowers, placed, faded, swayed and
// trodden as `renderer/grass/grass-material.js` does it and lit as the ground is. `Frame`
// and the shadow maps come from scene/frame.wgsl and `lit_and_hazed` from scene/glossy.wgsl;
// the constants in capitals are written from grass/grass_constants.rs. Nothing here leaves a
// pixel out: a clump fades by shrinking, so the GPU can tell which of a meadow's pixels are
// hidden before it shades any. Location 0 must match ClumpVertex::ATTRIBUTES and 1-3
// CoverInstance::ATTRIBUTES; `Grass` must match GrassValues in grass_renderer/pipelines.rs.

struct Grass {
  // xy: where ground cover grows round, in meters east and south of the camera's place on
  // the map. z: 1 when the avatar stands there, treading the grass down, else 0. w is unused.
  focus: vec4<f32>,
  // xy: the column and row of the cell the camera's place is in. zw: how many cells the
  // map is across and down. All whole numbers.
  camera_cell: vec4<f32>,
  // xy: the camera's place, in meters east and south of its cell's corner. zw are unused.
  within: vec4<f32>,
}

@group(1) @binding(0) var<uniform> grass: Grass;

struct VertexInput {
  // xyz: meters from the clump's root. w: how light the corner is.
  @location(0) corner: vec4<f32>,
  // xyz: the root, in meters east of its cell's corner, above sea level and south of the
  // corner. w: the clump's scale.
  @location(1) root_scale: vec4<f32>,
  // rgb: the clump's tint. a: its turn to go as the cover thins (CoverInstance::rank).
  @location(2) tint_rank: vec4<f32>,
  // xy: the cosine and sine of the clump's turn. zw: its cell's column and row.
  @location(3) turn_cell: vec4<f32>,
}

struct VertexOutput {
  @builtin(position) clip_position: vec4<f32>,
  // Linear colour.
  @location(0) color: vec3<f32>,
  // Where the point is, relative to the camera's place on the map.
  @location(1) position: vec3<f32>,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
  // The cell's corner from the camera's place, at the copy of the map nearest the camera:
  // whole cells first, which are exact, then the camera's own place within its cell.
  let cells = grass.camera_cell.zw;
  let apart = in.turn_cell.zw - grass.camera_cell.xy;
  let corner = (apart - cells * round(apart / cells)) * CELL_METERS - grass.within.xy;
  let root = vec3<f32>(corner.x + in.root_scale.x, in.root_scale.y, corner.y + in.root_scale.z);
  let scale = in.root_scale.w;

  // `cover_fade`: whole near the focus, a share of the clumps left at the radius
  // (`grass_fade` of rules::grass), and that share fading likewise at the far radius.
  let off = root.xz - grass.focus.xy;
  let far = length(off);
  let far_share = FAR_KEPT * THIN_SHARE;
  let cover = far_share * (1.0 - smoothstep(FAR_RADIUS * FADE_FROM, FAR_RADIUS, far))
    + (1.0 - far_share) * (1.0 - smoothstep(GRASS_RADIUS * FADE_FROM, GRASS_RADIUS, far));
  // `widening`: the fewer clumps stand, the wider each is drawn.
  let wider = inverseSqrt(clamp(cover / THIN_SHARE, FAR_KEPT, 1.0));
  // `seen_share`: nothing where a blade is too narrow on screen to show.
  let from_eye = max(length(root - frame.camera_position.xyz), frame.lens.z);
  let pixels = BLADE_WIDTH * scale * wider * frame.viewport.y / (2.0 * frame.lens.y * from_eye);
  let fade = min(cover, smoothstep(GONE_BELOW_BLADE_PIXELS, WHOLE_FROM_BLADE_PIXELS, pixels));
  // `clump_fade`: each clump has its own stretch of the fade to shrink over.
  let stretch = (1.0 - THIN_SHARE) * max(fade, far_share);
  let shown = saturate((fade - in.tint_rank.a * THIN_SHARE) / stretch);

  let scaled = in.corner.xyz * vec3<f32>(wider, 1.0, wider) * (scale * shown);
  let turned = vec3<f32>(
    scaled.x * in.turn_cell.x + scaled.z * in.turn_cell.y,
    scaled.y,
    scaled.z * in.turn_cell.x - scaled.x * in.turn_cell.y,
  );
  // `blade_bend`: roots stay put and tips move most.
  let height = in.corner.y / BLADE_HEIGHT;
  let bend = height * height * scale * shown;
  // `grass_gust` and `grass_sway`: two waves travelling over the ground, and a steady lean.
  let map = frame.place.xy + root.xz;
  let gust = sin(frame.gusts.x + map.x * QUICK_GUST_WAVE.x + map.y * QUICK_GUST_WAVE.y)
    + sin(frame.gusts.y + map.x * SLOW_GUST_WAVE) * SLOW_GUST_SHARE;
  let wind = frame.wind.z;
  let sway = (gust * (wind * GUST_PER_WIND + GUST_IN_STILL_AIR) * GUST_REACH + wind * WIND_LEAN) * bend;
  // `grass_tread` and `grass_push`: pressed down where the avatar stands, and pushed away
  // from its legs. A clump rooted exactly there has no side to be pushed to.
  let tread = (1.0 - smoothstep(TREAD_EDGE.x, TREAD_EDGE.y, far)) * bend * grass.focus.z;
  let aside = select(vec2<f32>(0.0), off / far, far > 0.0) * (tread * TREAD_PUSH);

  var out: VertexOutput;
  out.position = root + turned + vec3<f32>(sway.x + aside.x, -tread * TREAD_PRESS, sway.y + aside.y);
  out.clip_position = frame.view_projection * vec4<f32>(out.position, 1.0);
  out.color = in.tint_rank.rgb * in.corner.w;

  // Nothing of it shows: the corner is put where no triangle is drawn.
  if shown <= 0.0 {
    out.clip_position = vec4<f32>(0.0, 0.0, -1.0, 1.0);
  }

  return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
  // A blade is lit like the ground it grows from, whichever way it leans and from whichever
  // side it is seen, instead of flashing dark when seen from behind: its normal is
  // straight up, as `buildBladeClump` gives it.
  let up = vec3<f32>(0.0, 1.0, 0.0);

  return vec4<f32>(lit_and_hazed(in.color, GRASS_ROUGHNESS, 0.0, in.position, up, up), 1.0);
}
