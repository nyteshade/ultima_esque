// The flame of each of the frame's lamps that has one: a candle's, a sconce's, a lantern's,
// a hearth's fire. Each is a card standing upright at the foot of its flame and turned to
// the eye, on which the flame is worked out pixel by pixel: a teardrop that narrows to its
// tip, licked upward by rising turbulence that sways it and tears its top, white at its
// heart, through yellow and orange to dull red at the tips, and a soft glow round it in the
// air. It is light added to the picture, hidden by what stands nearer and leaving the depth
// as it was. Its size follows its lamp's strength (`RoomLights`), so it wavers and banks
// with it.
// scene/frame.wgsl is put ahead of this by shader_source.rs, with the constants of
// flame_constants.rs.

struct FlameOutput {
  @builtin(position) clip_position: vec4<f32>,
  // Where the point is round the flame: across in half-widths of the flame from its
  // middle, up in heights of the flame from its foot.
  @location(0) at_flame: vec2<f32>,
  // How bright the flame's heart is, as light.
  @location(1) @interpolate(flat) brightness: f32,
  // A number of the lamp's own, so neighbouring flames flicker out of step.
  @location(2) @interpolate(flat) seed: f32,
  // How wide the flame is against its height.
  @location(3) @interpolate(flat) slender: f32,
}

// A corner no triangle is drawn at.
const NOWHERE: vec4<f32> = vec4<f32>(0.0, 0.0, -1.0, 1.0);

// The figures of a flame's shape, in its own units (half-widths across, heights up):
// how much wider than its stated width a flame is at its belly (it is widest a third of
// the way up, where sqrt(y) * (1 - y)^0.9 peaks near 0.6, so 1.6 brings that to 1); how
// far the rising licks push its edge in or out toward the top; how far it sways at its
// tip; and how fast the licks are stretched up it against across it.
const BELLY: f32 = 1.6;
const TIP_NARROWING: f32 = 0.9;
const LICK_DEPTH: f32 = 2.2;
const SWAY: f32 = 0.7;
const LICK_STRETCH: vec2<f32> = vec2<f32>(0.8, 2.2);
// How many tongues a fire burns as for each unit of its width against its height: a
// candle's flame (a third as wide as tall) is one, a hearth's fire (as wide as tall) three.
const TONGUES_PER_SLENDERNESS: f32 = 2.8;
// How far apart in the noise neighbouring tongues are, so they rise and fall out of step.
const LANE_SEED_STEP: f32 = 5.3;
// The shortest a tongue of a fire is, as a share of the fire's height, and how fast each
// grows and shrinks, in turns of its noise a second.
const SHORTEST_TONGUE: f32 = 0.45;
const TONGUE_RATE: f32 = 1.3;
// How fast the whole flame sways, in turns of its noise a second.
const SWAY_RATE: f32 = 1.7;
// Where the edge softens: from this share of the way out from the middle to the edge.
const EDGE_SOFT_FROM: f32 = 0.55;
// Where the tips fade out: from this share of the flame's height to the top.
const TIP_FADE_FROM: f32 = 0.85;
// The heart's reach across (from, to, as shares of the way to the edge) and up.
const HEART_ACROSS: vec2<f32> = vec2<f32>(0.0, 0.4);
const HEART_UP: vec2<f32> = vec2<f32>(0.05, 0.4);
// How heat falls from the middle out and from the foot up, and how much the licks cool it.
const HEAT_ACROSS: f32 = 0.6;
const HEAT_UP: f32 = 0.45;
const HEAT_LICKS: f32 = 0.35;
// The heat at which the colour turns from tips to orange, orange to yellow, and yellow's
// end; and how much of the flame's brightness the coolest part keeps.
const ORANGE_FROM: f32 = 0.4;
const YELLOW_TO: f32 = 0.85;
const COOLEST_SHARE: f32 = 0.35;
// The glow: where it is centred up the flame, and how fast it falls off round that.
const GLOW_AT: f32 = 0.35;
const GLOW_FALLOFF: f32 = 7.0;
// A number for the lamp from its place: two figures with no common factor, and how many
// whole turns of the noise it spreads lamps over.
const SEED_WEAVE: vec2<f32> = vec2<f32>(0.1031, 0.1137);
const SEED_SPREAD: f32 = 97.0;

@vertex
fn vs_main(
  @builtin(vertex_index) corner: u32,
  @builtin(instance_index) index: u32,
) -> FlameOutput {
  var out: FlameOutput;
  let lamp = lamps[min(index, arrayLength(&lamps) - 1u)];
  let size = lamp.room.zw;

  out.clip_position = NOWHERE;

  if index >= frame.lights.x || size.y <= 0.0 {
    return out;
  }

  // 0 or 1 across and up the card, as a triangle strip.
  let card = vec2<f32>(f32(corner & 1u), f32((corner >> 1u) & 1u));
  let foot = lamp.at_reach.xyz;
  // Upright, turned about the vertical to face the eye; from straight above, along the
  // picture's own right.
  let to_eye = frame.camera_position.xyz - foot;
  let level = vec3<f32>(to_eye.x, 0.0, to_eye.z);
  let right = select(
    frame.camera_right.xyz,
    normalize(vec3<f32>(level.z, 0.0, -level.x)),
    dot(level, level) > 1e-8,
  );
  let half_width = size.x * 0.5 + size.y * FLAME_CARD_REACH.x;
  let below = size.y * FLAME_CARD_REACH.y;
  let above = size.y * (1.0 + FLAME_CARD_REACH.z);
  let across = (card.x * 2.0 - 1.0) * half_width;
  let up = mix(-below, above, card.y);
  let position = foot + right * across + vec3<f32>(0.0, up, 0.0);

  out.clip_position = frame.view_projection * vec4<f32>(position, 1.0);
  out.at_flame = vec2<f32>(across / max(size.x * 0.5, 1e-4), up / size.y);
  out.brightness = FLAME_BRIGHTNESS;
  out.seed = fract(dot(foot.xz, SEED_WEAVE)) * SEED_SPREAD;
  out.slender = size.x / size.y;
  return out;
}

// The figures of Dave Hoskins's "hash without sine" (2014), by which a number with no
// pattern the eye follows is made for each corner of the grid.
const HASH_WEAVE: vec2<f32> = vec2<f32>(0.1031, 0.1030);
const HASH_SHIFT: f32 = 33.33;

// The turbulence's three layers: how much of it each makes, how much finer each is than the
// one before, and how far each is moved so their grids do not line up.
const LAYER_SHARES: vec3<f32> = vec3<f32>(0.55, 0.3, 0.15);
const LAYER_FINER: vec2<f32> = vec2<f32>(2.1, 4.3);
const LAYER_SHIFT: vec2<f32> = vec2<f32>(7.3, 3.1);

// A number from 0 to 1 at each corner of the unit grid, with no pattern the eye follows.
fn grid_noise(at: vec2<f32>) -> f32 {
  let p = fract(at * HASH_WEAVE);
  let q = p + dot(p, p.yx + HASH_SHIFT);

  return fract((q.x + q.y) * q.x);
}

// Smooth noise from 0 to 1: the grid's numbers blended between corners.
fn smooth_noise(at: vec2<f32>) -> f32 {
  let cell = floor(at);
  let within = fract(at);
  let eased = within * within * (3.0 - 2.0 * within);
  let a = grid_noise(cell);
  let b = grid_noise(cell + vec2<f32>(1.0, 0.0));
  let c = grid_noise(cell + vec2<f32>(0.0, 1.0));
  let d = grid_noise(cell + vec2<f32>(1.0, 1.0));

  return mix(mix(a, b, eased.x), mix(c, d, eased.x), eased.y);
}

// Turbulence: three layers of smooth noise, each finer and fainter, from 0 to 1.
fn turbulence(at: vec2<f32>) -> f32 {
  return smooth_noise(at) * LAYER_SHARES.x
    + smooth_noise(at * LAYER_FINER.x + LAYER_SHIFT.x) * LAYER_SHARES.y
    + smooth_noise(at * LAYER_FINER.y + LAYER_SHIFT.y) * LAYER_SHARES.z;
}

@fragment
fn fs_main(in: FlameOutput) -> @location(0) vec4<f32> {
  let time = frame.place.z;
  // A fire wider than a candle's flame burns as several tongues side by side, each of its
  // own height and sway; a candle's is one.
  let tongues = max(1.0, floor(in.slender * TONGUES_PER_SLENDERNESS + 0.5));
  let across = (in.at_flame.x + 1.0) * 0.5 * tongues;
  let lane = clamp(floor(across), 0.0, tongues - 1.0);
  let x = (across - lane) * 2.0 - 1.0;
  let seed = in.seed + lane * LANE_SEED_STEP;
  let tall = select(
    1.0,
    mix(SHORTEST_TONGUE, 1.0, smooth_noise(vec2<f32>(seed, time * TONGUE_RATE))),
    tongues > 1.0,
  );
  let y = in.at_flame.y / tall;
  // The rising licks: turbulence carried up the flame as time goes by.
  let licks = turbulence(vec2<f32>(x, y) * LICK_STRETCH - vec2<f32>(0.0, time * FLAME_RISE_RATE) + seed);
  // The whole flame sways a little, more toward its tip.
  let sway = (smooth_noise(vec2<f32>(time * SWAY_RATE, seed)) - 0.5) * SWAY * y * y;
  // The teardrop: widest a third of the way up, narrowing to a point, its edge torn by
  // the licks toward the top.
  let up = clamp(y, 0.0, 1.0);
  let width = sqrt(up) * pow(1.0 - up, TIP_NARROWING) * BELLY + 1e-3;
  let edge = abs(x - sway) / width + (licks - 0.5) * LICK_DEPTH * up;
  let body = (1.0 - smoothstep(EDGE_SOFT_FROM, 1.0, edge)) * step(0.0, y)
    * (1.0 - smoothstep(TIP_FADE_FROM, 1.0, y));
  // The heart: the hottest, nearest the wick or the embers.
  let heart = (1.0 - smoothstep(HEART_ACROSS.x, HEART_ACROSS.y, edge))
    * (1.0 - smoothstep(HEART_UP.x, HEART_UP.y, y));
  // Hotter toward the middle and the foot, cooler toward the edge and the tips.
  let heat = saturate((1.0 - edge) * HEAT_ACROSS + (1.0 - up) * HEAT_UP - licks * HEAT_LICKS);
  var color = mix(FLAME_TIPS, FLAME_ORANGE, smoothstep(0.0, ORANGE_FROM, heat));
  color = mix(color, FLAME_YELLOW, smoothstep(ORANGE_FROM, YELLOW_TO, heat));
  color = mix(color, FLAME_HEART, heart);
  let flame = color * body * (COOLEST_SHARE + (1.0 - COOLEST_SHARE) * heat);
  // The glow in the air round it, centred a third of the way up the whole fire.
  let from_middle = vec2<f32>(in.at_flame.x * in.slender * 0.5, in.at_flame.y - GLOW_AT);
  let glow = exp(-dot(from_middle, from_middle) * GLOW_FALLOFF) * FLAME_GLOW_SHARE;

  return vec4<f32>((flame + FLAME_ORANGE * glow) * in.brightness, 0.0);
}
