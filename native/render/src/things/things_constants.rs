//! The figures the shaders of things on the land read, written into them from here.

use models::Surface;
use rules::grass::GUST_REACH;
use rules::models::lamp_glow::FLAME;

use super::surface_grain::{
  GRAIN_FLAT_SLOPE, GRAIN_RELIEF_METERS, GRAIN_SLOPE_GAIN, GRAIN_TEXELS, grain_span, has_grain,
};
use super::thing_levels::{GONE_BELOW_PIXELS, WHOLE_FROM_PIXELS};
use super::thing_vertex::{BRIGHTEST_COLOR, BYTE_VALUES, SEVEN_BITS};
use crate::narrow::narrow;
use crate::post::noise_constants;
use crate::shader_source::WgslConstant;

/// How fast the slow heave of a whole crown runs, in radians a second. Same value as the
/// `0.8` of `heave` in `renderer/models/foliage.js`.
pub(crate) const HEAVE_RATE: f64 = 0.8;

/// How fast the quick flutter of each cluster of leaves runs, in radians a second. Same
/// value as the `2.3` of `flutter` in foliage.js.
pub(crate) const FLUTTER_RATE: f64 = 2.3;

/// How fast the heave's phase changes with meters east and meters south, in radians a
/// meter. Same values as the `0.11` and `0.07` of `heave` in foliage.js.
const HEAVE_WAVE: [f32; 2] = [0.11, 0.07];

/// How fast the flutter's phase changes with meters east, up and south, in radians a
/// meter. Same values as the `0.9`, the bare `place.y` and the `0.7` of `flutter` in
/// foliage.js.
const FLUTTER_WAVE: [f32; 3] = [0.9, 1.0, 0.7];

/// How far a heave of 1 moves a leaf for each meter it is above the model's foot, in
/// meters. Same value as the `0.05` of `reach` in foliage.js.
const HEAVE_PER_METER: f32 = 0.05;

/// The heave is multiplied by the wind's strength times this, plus
/// [`HEAVE_IN_STILL_AIR`]. Same value as the `2.2` in `positionNode` of foliage.js.
const HEAVE_PER_WIND: f32 = 2.2;

/// How much of the heave moves the leaves when the air is still. Same value as the `0.25`
/// in `positionNode` of foliage.js.
const HEAVE_IN_STILL_AIR: f32 = 0.25;

/// How far a flutter of 1 moves a leaf along the wind and up, in meters, before the
/// wind's strength is counted. Same values as the `0.035` and `0.02` in `positionNode` of
/// foliage.js.
const FLUTTER_REACH: [f32; 2] = [0.035, 0.02];

/// What is added to the wind's strength before it multiplies the flutter. Same value as
/// the `0.2` in `positionNode` of foliage.js.
const FLUTTER_IN_STILL_AIR: f32 = 0.2;

/// The level direction the wind pushes everything along, east and south, one meter long:
/// the way a gust moves the tip of a blade of grass (`rules::grass::GUST_REACH`), so that
/// leaves and grass lean the same way. The browser version's leaves heave along (1, 0.6),
/// which is within two degrees of it.
fn wind_heading() -> [f32; 2] {
  let [east, south] = GUST_REACH;
  let length = (east * east + south * south).sqrt();

  [narrow(east / length), narrow(south / length)]
}

/// The figures things_shared.wgsl unpacks a corner and moves it in the wind by, as WGSL
/// `const` lines.
pub(super) fn wind_constants() -> Vec<WgslConstant> {
  vec![
    WgslConstant::Vec2("HEAVE_WAVE", HEAVE_WAVE),
    WgslConstant::Vec3("FLUTTER_WAVE", FLUTTER_WAVE),
    WgslConstant::F32("HEAVE_PER_METER", HEAVE_PER_METER),
    WgslConstant::F32("HEAVE_PER_WIND", HEAVE_PER_WIND),
    WgslConstant::F32("HEAVE_IN_STILL_AIR", HEAVE_IN_STILL_AIR),
    WgslConstant::Vec2("FLUTTER_REACH", FLUTTER_REACH),
    WgslConstant::F32("FLUTTER_IN_STILL_AIR", FLUTTER_IN_STILL_AIR),
    WgslConstant::Vec2("WIND_HEADING", wind_heading()),
    WgslConstant::F32("BRIGHTEST_COLOR", BRIGHTEST_COLOR),
    WgslConstant::F32("SIGNED_BYTE_WHOLE", SEVEN_BITS),
    WgslConstant::F32("BYTE_VALUES", BYTE_VALUES),
  ]
}

/// The figures things.wgsl needs besides the wind's and the lighting's: what each surface
/// is, how rough, the colour of a lamp's flame, and the sizes on screen a thing thins out
/// between.
pub(super) fn surface_constants() -> Vec<WgslConstant> {
  // Still water seen into shows little of what lies under it: most of the light that
  // enters it is taken up in a hand's depth, so its body is drawn at this share of the
  // colour it is painted, and the sky and the street it mirrors lie over that.
  const WATER_SEEN_INTO: f32 = 0.4;

  let id = |surface: Surface| u32::from(surface.id());
  let mut constants = vec![
    WgslConstant::Floats(
      "SURFACE_ROUGHNESS",
      Surface::ALL.map(Surface::roughness).to_vec(),
    ),
    WgslConstant::U32("SURFACE_LEAF", id(Surface::Leaf)),
    WgslConstant::U32("SURFACE_GLASS", id(Surface::Glass)),
    WgslConstant::U32("SURFACE_LIT_GLASS", id(Surface::LitGlass)),
    WgslConstant::U32("SURFACE_GLOW", id(Surface::Glow)),
    WgslConstant::U32("SURFACE_WATER", id(Surface::Water)),
    WgslConstant::F32("WATER_SEEN_INTO", WATER_SEEN_INTO),
    WgslConstant::Floats(
      "SURFACE_WETS",
      Surface::ALL
        .map(|surface| if surface.wets_in_rain() { 1.0 } else { 0.0 })
        .to_vec(),
    ),
    WgslConstant::Vec3(
      "FLAME_COLOR",
      rules::color::srgb_to_linear(FLAME).map(narrow),
    ),
    WgslConstant::F32("GONE_BELOW_PIXELS", narrow(GONE_BELOW_PIXELS)),
    WgslConstant::F32("WHOLE_FROM_PIXELS", narrow(WHOLE_FROM_PIXELS)),
  ];

  constants.extend(noise_constants());
  constants.extend(grain_constants());

  constants
}

/// How sharply the grain changes from the picture laid on from one side of a model to the
/// next, as the power each side's share (how much the surface faces it) is raised to. At
/// 1 a surface at 45 degrees shows two pictures half and half and reads as blurred; at 4
/// one side has sixteen times the other's share by 27 degrees off the diagonal, so a
/// wall shows one picture cleanly and only the turn of a round trunk blends.
const GRAIN_SIDE_SHARPNESS: f32 = 4.0;

/// A side whose share is under this is not read: a fiftieth of the gray is under half a
/// step of what the picture stores, and on a flat wall two of the three sides fall under
/// it, so most surfaces read one picture, not three.
const GRAIN_LEAST_SHARE: f32 = 0.02;

/// The way a part runs, as it reaches a pixel, is taken as a direction only when at least
/// this long, in meters of its one: packed it is one to within half a step of a byte, and
/// along one part it stays so; only between a part with a direction and one without does
/// it shrink, and under half of one the point is more the part without.
const ALONG_LEAST: f32 = 0.5;

/// A part running within this of south or north (the south part of its direction, of one)
/// takes east, not south, as the direction its frame is crossed with: the cross product
/// is then never shorter than 0.43 of one, the sine of the 25 degrees this leaves.
const ALONG_NEAR_SOUTH: f32 = 0.9;

/// The figures things_grain.wgsl lays the grain on by.
fn grain_constants() -> Vec<WgslConstant> {
  vec![
    WgslConstant::Pairs("GRAIN_SPAN", Surface::ALL.map(grain_span).to_vec()),
    WgslConstant::Floats(
      "SURFACE_HAS_GRAIN",
      Surface::ALL
        .map(|surface| if has_grain(surface) { 1.0 } else { 0.0 })
        .to_vec(),
    ),
    WgslConstant::F32("GRAIN_TEXELS", narrow(f64::from(GRAIN_TEXELS))),
    WgslConstant::F32("GRAIN_SLOPE_GAIN", narrow(GRAIN_SLOPE_GAIN)),
    WgslConstant::F32("GRAIN_FLAT_SLOPE", narrow(GRAIN_FLAT_SLOPE)),
    WgslConstant::F32("GRAIN_RELIEF_METERS", narrow(GRAIN_RELIEF_METERS)),
    WgslConstant::F32("GRAIN_SIDE_SHARPNESS", GRAIN_SIDE_SHARPNESS),
    WgslConstant::F32("GRAIN_LEAST_SHARE", GRAIN_LEAST_SHARE),
    WgslConstant::F32("ALONG_LEAST", ALONG_LEAST),
    WgslConstant::F32("ALONG_NEAR_SOUTH", ALONG_NEAR_SOUTH),
  ]
}
