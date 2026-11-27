//! The figures of wet ground, as the shaders of what rain falls on read them.

use rules::wet_ground::{WET_DARKER, WET_SMOOTHER};

use crate::narrow::narrow;
use crate::shader_source::WgslConstant;

/// How wide the hollows of a paved or stone surface that hold rain water are, in meters:
/// flags settle and wear in dips a pace or two across.
const HOLLOW_SPAN: f32 = 1.7;

/// How much of a surface lies in a hollow deep enough to hold water once it is soaked: the
/// share of the hollows' pattern, 0-1, above which water stands, and how far above that
/// a puddle reaches its full depth. With a third of the pattern under water at full wet,
/// a street after rain shows scattered puddles between drier crowns.
const HOLLOW_FROM: [f32; 2] = [0.62, 0.12];

/// How much darker a joint between flags is (the grain's gray below 1) for water to stand
/// in it fully: a quarter darker is a joint, not a mottle of the stone.
const JOINT_GAIN: f32 = 4.0;

/// How wet a surface must be, 0-1, before water stands on it at all, and at what wetness
/// the puddles are full: water pools once the stone is soaked, and steady rain soaks the
/// ground to about 0.7 (`rules::wet_ground`), so the puddles are full a little before.
const POOLS_FROM: [f32; 2] = [0.25, 0.6];

/// How level a surface must be for water to stand on it: the upward share of its normal
/// from which water begins to stay, and from which it stays whole. Paving laid to a fall
/// of one in twenty holds puddles; a roof's pitch sheds them.
const LEVEL_FROM: [f32; 2] = [0.97, 0.995];

/// How much darker standing water leaves the stone under it, as a share of its colour: a
/// film of water over dark wet stone lets little of it show, and most of what shows is
/// the sky mirrored.
const POOL_DARKER: f32 = 0.55;

/// How rough standing water is to light: still water, about as smooth as anything is
/// taken to be, so a lamp shows in it as a sharp reflection.
const POOL_ROUGHNESS: f32 = 0.05;

/// How much of the sky a soaked surface mirrors where no water stands, against a puddle's
/// whole share: the wet film is broken by the stone's own grain.
const FILM_MIRRORS: f32 = 0.35;

/// How soaking darkens a surface and smooths it to light (`rules::wet_ground`), as WGSL
/// `const` lines: `WET_DARKER`, the share of its colour it loses, and `WET_SMOOTHER`, the
/// roughness it takes off; and, the picture's own, how water stands in the hollows and
/// joints of a soaked surface and mirrors the sky. How wet it is travels in the frame's group (`wetness()` of
/// scene/frame.wgsl).
pub(crate) fn wet_constants() -> Vec<WgslConstant> {
  vec![
    WgslConstant::F32("WET_DARKER", narrow(WET_DARKER)),
    WgslConstant::F32("WET_SMOOTHER", narrow(WET_SMOOTHER)),
    WgslConstant::F32("WET_HOLLOW_SPAN", HOLLOW_SPAN),
    WgslConstant::Vec2("WET_HOLLOW_FROM", HOLLOW_FROM),
    WgslConstant::F32("WET_JOINT_GAIN", JOINT_GAIN),
    WgslConstant::Vec2("WET_POOLS_FROM", POOLS_FROM),
    WgslConstant::Vec2("WET_LEVEL_FROM", LEVEL_FROM),
    WgslConstant::F32("WET_POOL_DARKER", POOL_DARKER),
    WgslConstant::F32("WET_POOL_ROUGHNESS", POOL_ROUGHNESS),
    WgslConstant::F32("WET_FILM_MIRRORS", FILM_MIRRORS),
  ]
}
