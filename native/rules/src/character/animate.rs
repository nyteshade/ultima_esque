//! How the figure's limbs move. Mirrors `animate` in `renderer/character/character.js`,
//! figure for figure and in its order of operations.

use std::f64::consts::PI;

use world::js_number::{acos, atan2, cos, hypot, max, min, sin};

use super::figure_pose::FigurePose;
use super::gait::Gait;
use super::joint::{BOOT_FORWARD, BOOT_LENGTH, HALVES, LEG_HALF, LEG_RADIUS, SOLE_BELOW_ANKLE};
use super::stance::Stance;
use crate::frame_step::frame_length;

/// How far one full walking cycle carries the figure, in meters. Same value as `STRIDE`.
const STRIDE: f64 = 1.5;
/// Fastest the limbs cycle however fast the figure travels, in cycles per second. Same
/// value as `MAX_CADENCE`.
const MAX_CADENCE: f64 = 3.2;
/// How far a figure's hips come down when it sits with its thighs level, in meters. Same
/// value as `SITTING_DROP`.
pub(super) const SITTING_DROP: f64 = 0.43;
/// Speed at which the figure counts as fully moving, in meters a second. Same value as
/// `speed / 1.2`.
const MOVING_AT: f64 = 1.2;
/// Speed at which the figure is in a full hurry, in meters a second. Same value as
/// `speed / 7`.
const HURRY_AT: f64 = 7.0;
/// A full turn is this many times pi, in radians. Same value as `Math.PI * 2`.
const PIS_IN_A_TURN: f64 = 2.0;
/// How far the body leans forward swimming, flying and sitting, in radians. Same values
/// as `1.2`, `0.55` and `0.04` in `wanted`.
const SWIM_LEAN: f64 = 1.2;
/// See [`SWIM_LEAN`].
const FLIGHT_LEAN: f64 = 0.55;
/// See [`SWIM_LEAN`].
const SEATED_LEAN: f64 = 0.04;
/// How far the body leans standing, and how much more in a full hurry, in radians. Same
/// values as `0.05 + 0.18 * hurry`.
const STANDING_LEAN: f64 = 0.05;
/// See [`STANDING_LEAN`].
const HURRY_LEAN: f64 = 0.18;
/// How quickly the body takes up a new lean, per second. Same value as `dt * 5`.
const LEAN_RATE: f64 = 5.0;
/// How fast and how far a figure at rest sways from foot to foot, in radians a second
/// and radians. Same values as `Math.sin(idle * 0.31) * 0.025`.
const SWAY_RATE: f64 = 0.31;
/// See [`SWAY_RATE`].
const SWAY_REACH: f64 = 0.025;
/// How far the legs swing at a walk, and how much further in a full hurry, in radians.
/// Same values as `0.5 + 0.45 * hurry`.
const WALK_SWING: f64 = 0.5;
/// See [`WALK_SWING`].
const HURRY_SWING: f64 = 0.45;
/// How far a swimmer's legs kick, in radians. Same value as `kick`.
const KICK: f64 = 0.45;
/// How fast a swimmer kicks, in radians of the kick a second: nearly a kick a second.
/// Same value as `KICK_RATE` in character.js.
const KICK_RATE: f64 = 5.0;
/// How far the knee bends for each radian the leg swings on the ground and kicks in the
/// water. Same values as `swing * 1.3 + kick * 0.6`.
const KNEE_PER_SWING: f64 = 1.3;
/// See [`KNEE_PER_SWING`].
const KNEE_PER_KICK: f64 = 0.6;
/// Thigh and knee of a seated figure, in radians: thighs level, shins hanging. Same
/// values as `-1.5` and `1.5`.
const SEATED_THIGH: f64 = -1.5;
/// See [`SEATED_THIGH`].
const SEATED_KNEE: f64 = 1.5;
/// How far a boot's heel reaches behind the ankle, in meters. Same sum as
/// `HEEL_BEHIND_ANKLE`.
const HEEL_BEHIND_ANKLE: f64 = BOOT_LENGTH / HALVES - BOOT_FORWARD;
/// How far above level the thighs of someone sitting on the ground are drawn up, in
/// radians: about 35 degrees, the knees a forearm's length off the ground, as one sits by a
/// fire with the feet planted. Same value as `KNEES_UP`.
const KNEES_UP: f64 = 0.6;

/// How far forward of straight down the shins of someone sitting on the ground lean, in
/// radians, so that the heels of the boots are on the ground the thighs rest on. The hips
/// are a thigh's thickness above the ground, the knees a thigh's length up from there at
/// [`KNEES_UP`], and from the knee the shin and the boot's sole reach down
/// `LEG_HALF + SOLE_BELOW_ANKLE` along the shin while the heel reaches
/// [`HEEL_BEHIND_ANKLE`] behind it: the lean at which that lowest corner comes to the
/// ground. About 60 degrees. Same sum as `SHINS_FORWARD`.
fn shins_forward() -> f64 {
  atan2(HEEL_BEHIND_ANKLE, LEG_HALF + SOLE_BELOW_ANKLE)
    + acos(
      (LEG_RADIUS + LEG_HALF * sin(KNEES_UP))
        / hypot(LEG_HALF + SOLE_BELOW_ANKLE, HEEL_BEHIND_ANKLE),
    )
}

/// A seated figure's upper arms, in radians, and how fast and how far they stir. Same
/// values as `-0.55 + Math.sin(idle * 0.5 + index * 2) * 0.05`.
const SEATED_ARM: f64 = -0.55;
/// See [`SEATED_ARM`].
const SEATED_STIR_RATE: f64 = 0.5;
/// See [`SEATED_ARM`].
const SEATED_STIR_REACH: f64 = 0.05;
/// The two arms stir this far out of step, in radians. Same value as both `index * 2`.
const ARM_STAGGER: f64 = 2.0;
/// The arms swing this share of the legs' swing. Same value as `-swing * 0.8`.
const ARM_PER_SWING: f64 = 0.8;
/// How fast and how far loose arms stir on a figure at rest. Same values as
/// `Math.sin(idle * 0.9 + index * 2) * 0.04`.
const LOOSE_STIR_RATE: f64 = 0.9;
/// See [`LOOSE_STIR_RATE`].
const LOOSE_STIR_REACH: f64 = 0.04;
/// Upper arms in flight (back) and swimming (reaching ahead), in radians. Same values as
/// `0.5` and `-2.6`.
const FLIGHT_ARM: f64 = 0.5;
/// See [`FLIGHT_ARM`].
const SWIM_ARM: f64 = -2.6;
/// How far the arms are held out from the body on the ground and otherwise, in radians.
/// Same values as `0.06` and `0.2`.
const ARM_OUT_GROUND: f64 = 0.06;
/// See [`ARM_OUT_GROUND`].
const ARM_OUT_OTHER: f64 = 0.2;
/// Bend of the elbow sitting, on the ground at rest, how much more in a full hurry, and
/// otherwise, in radians. Same values as `-0.7`, `-0.25 - 0.6 * hurry * moving`, `-0.15`.
const SEATED_ELBOW: f64 = -0.7;
/// See [`SEATED_ELBOW`].
const GROUND_ELBOW: f64 = -0.25;
/// See [`SEATED_ELBOW`].
const HURRY_ELBOW: f64 = 0.6;
/// See [`SEATED_ELBOW`].
const OTHER_ELBOW: f64 = -0.15;
/// How far a full wind lifts the cloak, how far its gusts add to that, and the two rates
/// the gusts beat at. Same values as `0.22 + 0.12 * Math.sin(idle * 6.5) * Math.sin(idle
/// * 2.3)`.
const WIND_LIFT: f64 = 0.22;
/// See [`WIND_LIFT`].
const GUST_LIFT: f64 = 0.12;
/// See [`WIND_LIFT`].
const GUST_RATE_FAST: f64 = 6.5;
/// See [`WIND_LIFT`].
const GUST_RATE_SLOW: f64 = 2.3;
/// How far the cloak hangs out at rest, streams behind a runner and streams in flight,
/// in radians. Same values as `0.06 + 0.5 * hurry * moving + (… ? 0.5 : 0)`.
const CLOAK_REST: f64 = 0.06;
/// See [`CLOAK_REST`].
const CLOAK_STREAM: f64 = 0.5;
/// See [`CLOAK_REST`].
const CLOAK_FLIGHT: f64 = 0.5;
/// How high a stride bobs the body, in meters, and how fast and how far breathing lifts
/// it. Same values as `0.045` and `Math.sin(idle * 1.1) * 0.006`.
const BOB: f64 = 0.045;
/// See [`BOB`].
const BREATH_RATE: f64 = 1.1;
/// See [`BOB`].
const BREATH_REACH: f64 = 0.006;

/// Moves the figure's limbs for one frame: the gait before and the frame in, the gait
/// after and the pose out.
///
/// On the ground the legs and arms swing in step with the distance covered, so the feet
/// keep pace with the ground at walking speeds. In flight the figure leans forward with
/// its arms back, and under water it lies forward and kicks.
///
/// `dt` is the frame's length in seconds and `speed` the figure's speed in meters a
/// second; `cloth_wind` is how hard the wind blows on its clothes, 0–1
/// (`clothWind.value`). Nothing else moves it: no clock is read, so a frame of no length
/// moves nothing, a swimmer's kick included. Every angle goes through `Math.sin` or
/// `Math.cos` in the JavaScript, so an answer can differ from it in the last places.
#[must_use]
pub fn animate(
  gait: &Gait,
  dt: f64,
  speed: f64,
  stance: Stance,
  cloth_wind: f64,
) -> (Gait, FigurePose) {
  let dt = frame_length(dt);
  let moving = min(1.0, speed / MOVING_AT);
  let hurry = min(1.0, speed / HURRY_AT);
  let cadence = min(MAX_CADENCE, speed / STRIDE);
  let wanted = match stance {
    Stance::Swimming => SWIM_LEAN,
    Stance::Flying => FLIGHT_LEAN,
    Stance::Sitting | Stance::SittingOnGround => SEATED_LEAN,
    Stance::Ground => STANDING_LEAN + HURRY_LEAN * hurry,
  };
  let phase = gait.phase + cadence * PI * PIS_IN_A_TURN * dt;
  let idle = gait.idle + dt;
  // Nobody stands quite still: a figure at rest breathes, shifts its weight from foot to
  // foot and lets its arms hang loose.
  let body_sway = sin(idle * SWAY_RATE) * SWAY_REACH * (1.0 - moving);
  let lean = gait.lean + (wanted - gait.lean) * min(1.0, dt * LEAN_RATE);
  let on_ground = stance == Stance::Ground;
  // On a seat or on the ground, the body is held the same; only the legs differ.
  let seated = matches!(stance, Stance::Sitting | Stance::SittingOnGround);
  let swimming = stance == Stance::Swimming;
  let swing = if on_ground {
    (WALK_SWING + HURRY_SWING * hurry) * moving
  } else {
    0.0
  };
  let kick = if swimming { KICK } else { 0.0 };
  // A swimmer kicks by the figure's own time, which the frames count out, as its stride
  // is: when no frame time passes, nothing moves.
  let beat = if swimming { idle * KICK_RATE } else { phase };
  let leg = |index: f64| {
    let stride = sin(beat + index * PI);

    if stance == Stance::SittingOnGround {
      // The thighs are drawn up by `KNEES_UP` and the shins lean `shins_forward`, whatever
      // the body's own lean, which the hip is turned back by.
      [
        -(PI / HALVES + KNEES_UP) - lean,
        PI / HALVES + KNEES_UP - shins_forward(),
      ]
    } else if seated {
      [SEATED_THIGH, SEATED_KNEE]
    } else {
      [
        -(swing + kick) * stride,
        (swing * KNEE_PER_SWING + kick * KNEE_PER_KICK) * max(0.0, -cos(beat + index * PI)),
      ]
    }
  };
  let arm = |index: f64, side: f64| {
    let stride = sin(beat + (index + 1.0) * PI);
    let upper = match stance {
      Stance::Sitting | Stance::SittingOnGround => {
        SEATED_ARM + sin(idle * SEATED_STIR_RATE + index * ARM_STAGGER) * SEATED_STIR_REACH
      }
      Stance::Ground => {
        -swing * ARM_PER_SWING * stride
          + sin(idle * LOOSE_STIR_RATE + index * ARM_STAGGER) * LOOSE_STIR_REACH * (1.0 - moving)
      }
      Stance::Flying => FLIGHT_ARM,
      Stance::Swimming => SWIM_ARM,
    };
    let out = side
      * if on_ground {
        ARM_OUT_GROUND
      } else {
        ARM_OUT_OTHER
      };
    let elbow = match stance {
      Stance::Sitting | Stance::SittingOnGround => SEATED_ELBOW,
      Stance::Ground => GROUND_ELBOW - HURRY_ELBOW * hurry * moving,
      Stance::Flying | Stance::Swimming => OTHER_ELBOW,
    };

    [upper, out, elbow]
  };
  // A cloak streams behind a runner, and lifts and snaps in a wind.
  let blown =
    cloth_wind * (WIND_LIFT + GUST_LIFT * sin(idle * GUST_RATE_FAST) * sin(idle * GUST_RATE_SLOW));
  let cloak = CLOAK_REST
    + CLOAK_STREAM * hurry * moving
    + if stance == Stance::Flying {
      CLOAK_FLIGHT
    } else {
      0.0
    }
    + if seated { 0.0 } else { blown };
  let breath = sin(idle * BREATH_RATE) * BREATH_REACH;
  let body_lift = match stance {
    Stance::Sitting => -SITTING_DROP + breath,
    // Someone on a seat rises and falls a little with their breath. On the ground the
    // boots are planted, and the breath must not push them into it.
    Stance::SittingOnGround => -SITTING_DROP,
    Stance::Ground => sin(phase).abs() * BOB * moving + breath,
    Stance::Flying | Stance::Swimming => 0.0,
  };

  (
    Gait { phase, idle, lean },
    FigurePose {
      body_lean: lean,
      body_sway,
      body_lift,
      legs: [leg(0.0), leg(1.0)],
      arms: [arm(0.0, -1.0), arm(1.0, 1.0)],
      cloak,
    },
  )
}
