//! The figures of how three.js lights a surface with a sheen, which the browser version's
//! water and bubbles are `MeshStandardMaterial`s of. glossy.wgsl reads them.

use rules::color::srgb_to_linear;
use rules::interiors::room_light::{
  NEAREST_FALLOFF, ROOM_PANE_DAY_BYTES, ROOM_PANE_NIGHT_BYTES, room_around,
};

use crate::narrow::narrow;
use crate::shader_source::WgslConstant;

/// The share of light a surface that is not metal mirrors when it is faced squarely. Same
/// value as the `vec3( 0.04 )` of `setupSpecular` in three.js's `MeshStandardNodeMaterial.js`.
const MIRROR_SHARE: f32 = 0.04;

/// The smoothest a surface is taken to be, so that a light still shows a highlight on it.
/// Same value as the `0.045` in three.js's `getRoughness.js` and `BRDF_GGX.js`.
const LEAST_ROUGHNESS: f32 = 0.045;

/// The two figures of the curve by which a surface mirrors more the more it is glanced
/// along. Same values as the `-5.55473` and `-6.98316` in three.js's `F_Schlick.js`.
const GLANCE_CURVE: [f32; 2] = [-5.55473, -6.98316];

/// Averaged over every angle, a surface mirrors its squarely-faced share plus this share of
/// the rest. Same value as the `0.047619` (one in twenty-one) in `computeMultiscattering`
/// of three.js's `PhysicalLightingModel.js`.
const AVERAGE_GLANCE_SHARE: f32 = 0.047_619;

/// The least the two halves of the highlight's shadowing term may add up to, so that a
/// surface seen and lit exactly edge-on does not divide by zero. Same value as `EPSILON`
/// in three.js's `MathNode.js`.
const LEAST_SHADOWING: f32 = 1e-6;

/// The nearest a lamp is taken to be from what it lights, in meters, for its direction: a
/// millimeter, far nearer than any surface stands to a flame.
const LAMP_NEAREST_METERS: f32 = 0.001;

/// How far a surface within a wall's thickness of a room's side must face out through that
/// side to be taken as the wall's outside face and lit as out of doors: the cosine of the
/// angle between its normal and the side's, here 60 degrees. A wall's faces are square to
/// it (cosine 1), the sides of a window's opening run across it (cosine 0), and anything
/// between that leans out more than it lies along is outside.
const ROOM_FACES_OUT: f32 = 0.5;

/// The figures glossy.wgsl needs, as WGSL `const` lines.
pub(crate) fn gloss_constants() -> Vec<WgslConstant> {
  vec![
    WgslConstant::F32("GLOSS_MIRROR_SHARE", MIRROR_SHARE),
    WgslConstant::F32("GLOSS_LEAST_ROUGHNESS", LEAST_ROUGHNESS),
    WgslConstant::Vec2("GLOSS_GLANCE_CURVE", GLANCE_CURVE),
    WgslConstant::F32("GLOSS_AVERAGE_GLANCE_SHARE", AVERAGE_GLANCE_SHARE),
    WgslConstant::F32("GLOSS_LEAST_SHADOWING", LEAST_SHADOWING),
    WgslConstant::F32("PI", std::f32::consts::PI),
    WgslConstant::F32("LAMP_NEAREST_METERS", LAMP_NEAREST_METERS),
    WgslConstant::F32("LAMP_NEAREST_FALLOFF", narrow(NEAREST_FALLOFF)),
    WgslConstant::F32("ROOM_FACES_OUT", ROOM_FACES_OUT),
    // What a matt white surface sends back of the room's light all round, facing up and
    // facing down: its strength over pi, as `Light` sets the sky's.
    WgslConstant::Vec3(
      "ROOM_AROUND_UP",
      room_around(1.0).map(|part| narrow(part / std::f64::consts::PI)),
    ),
    // A window pane seen from inside a room, by day and by night (`room_pane`).
    WgslConstant::Vec3(
      "ROOM_PANE_DAY",
      srgb_to_linear(ROOM_PANE_DAY_BYTES).map(narrow),
    ),
    WgslConstant::Vec3(
      "ROOM_PANE_NIGHT",
      srgb_to_linear(ROOM_PANE_NIGHT_BYTES).map(narrow),
    ),
    WgslConstant::Vec3(
      "ROOM_AROUND_DOWN",
      room_around(-1.0).map(|part| narrow(part / std::f64::consts::PI)),
    ),
  ]
}
