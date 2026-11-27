//! One frame of the avatar's movement. Mirrors `update` in `renderer/avatar.js`, figure
//! for figure and in its order of operations.

use world::js_number::{atan2, cos, hypot, max, min, sin};

use super::avatar_input::AvatarInput;
use super::avatar_state::{AvatarState, NOTICE_SECONDS};
use super::avatar_world::AvatarWorld;
use super::notice::Notice;
use crate::collision::Surface;
use crate::frame_step::frame_length;
use crate::rules_error::RulesError;
use crate::spot::Spot;

/// Walking speed, in tiles per second, before the ground's speed class and the slope.
/// Same value as `WALK_SPEED` in avatar.js.
pub const WALK_SPEED: f64 = 0.5;

/// Running speed, in tiles per second. Same value as `RUN_SPEED` in avatar.js.
pub const RUN_SPEED: f64 = 3.0;

/// Flying speed, in tiles per second. Same value as `FLY_SPEED` in avatar.js.
const FLY_SPEED: f64 = 5.0;

/// Flying speed with Shift held, in tiles per second. Same value as `FLY_BOOST_SPEED`.
const FLY_BOOST_SPEED: f64 = 100.0;

/// How high the avatar hovers above the ground or sea while flying, in meters. Same
/// value as `FLY_CLEARANCE` in avatar.js.
const FLY_CLEARANCE: f64 = 30.0;

/// How far below the surface a swimmer's feet are, in meters. Same value as
/// `FLOAT_DEPTH` in avatar.js.
const FLOAT_DEPTH: f64 = 0.55;

/// Steepest slope the avatar can climb on foot, as rise over run: about 52 degrees. Same
/// value as `MAX_CLIMB` in avatar.js.
const MAX_CLIMB: f64 = 1.3;

/// The share of open-ground speed taken where a speed class gives none: the avatar wades
/// and swims where the walk grid says nothing moves. Same value as `|| 0.45`.
const SPEED_WHERE_NONE: f64 = 0.45;

/// A step shorter than this, in meters, has no slope worth measuring. Same value as
/// `run < 1e-4`.
const SHORTEST_RUN: f64 = 1e-4;

/// How much each unit of slope slows a climb or speeds a descent. Same value as
/// `rise * 0.9`.
const GRADE_PER_SLOPE: f64 = 0.9;

/// The slowest and the fastest a slope makes walking, as shares of level speed. Same
/// values as `Math.min(1.15, Math.max(0.3, …))`.
const SLOWEST_GRADE: f64 = 0.3;
/// See [`SLOWEST_GRADE`].
const FASTEST_GRADE: f64 = 1.15;

/// How quickly the pace follows the slope, per second. Same value as `dt * 6`.
const GRADE_RATE: f64 = 6.0;

/// How quickly the figure turns to face the way it goes, per second. Same value as
/// `dt * 12`.
const TURN_RATE: f64 = 12.0;

/// The ground must be this far below floating depth before the avatar swims, in meters,
/// so it does not flicker between wading and swimming. Same value as `afloat - 0.05`.
const SWIM_MARGIN: f64 = 0.05;

/// How fast a swimmer goes down while diving, in meters per second. Same value as `2.4`.
const DIVE_RATE: f64 = 2.4;

/// How fast a swimmer drifts back up, in meters per second, and how much holding "rise"
/// adds to that. Same values as `-1.2 + depth * 1.6`.
const DRIFT_UP_RATE: f64 = -1.2;
/// See [`DRIFT_UP_RATE`].
const RISE_RATE: f64 = 1.6;

/// How quickly the avatar's height follows where it should be, per second, in flight and
/// otherwise. Same values as `state.flying ? 3 : 14`.
const FLIGHT_SETTLE_RATE: f64 = 3.0;
/// See [`FLIGHT_SETTLE_RATE`].
const GROUND_SETTLE_RATE: f64 = 14.0;

/// How far below the surface the feet must be for the head to be under, in meters, when
/// swimming (lying forward) and when standing. Same values as
/// `state.swimming ? 0.95 : 1.6`.
const HEAD_UNDER_SWIMMING: f64 = 0.95;
/// See [`HEAD_UNDER_SWIMMING`].
const HEAD_UNDER_STANDING: f64 = 1.6;

/// The share of open-ground speed the ground under the avatar allows.
fn speed_multiplier(world: &AvatarWorld<'_>, x: f64, y: f64) -> Result<f64, RulesError> {
  let index = world
    .sampler
    .speed_class_at(x, y)
    .ok_or(RulesError::NoSpeedClassThere { x, y })?;
  let multiplier = world
    .manifest
    .speed_classes
    .get(usize::from(index))
    .ok_or(RulesError::SpeedClassNotListed {
      index,
      listed: world.manifest.speed_classes.len(),
    })?
    .multiplier;

  // `multiplier || 0.45`: zero and NaN both give the fallback.
  Ok(if multiplier == 0.0 || multiplier.is_nan() {
    SPEED_WHERE_NONE
  } else {
    multiplier
  })
}

/// Advances the avatar by `dt` seconds: the state before, what is held and the time in,
/// the state after out. Nothing else is read or kept, so the same three always give the
/// same answer.
///
/// On the ground the avatar is stopped by the world's walkability data and slides along
/// boundaries; a slope of the ground slows a climb, and one too steep refuses it, while a
/// step onto or off an ice floe or a bridge's deck is never a slope. The sea does not stop
/// it: it wades in, and once out of its depth it swims at the surface, dives as far as
/// the seabed while "dive" is held and comes back up on its own. The surface it swims at
/// is the sea's as `world.sea` has it at this moment: it floats where the tide and the swell
/// have carried the water, and is carried up and down with it, as it is on a floe. While
/// flying it hovers above the terrain and nothing blocks it.
///
/// With the camera's angle at 0 the position after is the JavaScript's to the last bit.
/// At any other angle the direction goes through `Math.sin` and `Math.cos`, and the
/// heading always goes through `Math.atan2`, so those can differ in the last places.
///
/// # Errors
///
/// [`RulesError::NoSpeedClassThere`] when the avatar's position is not a finite number,
/// and [`RulesError::SpeedClassNotListed`] when the walk grid names a speed class the
/// manifest lacks. Both only when something is held; the JavaScript throws a `RangeError`
/// with the same words.
pub fn step(
  world: &AvatarWorld<'_>,
  state: &AvatarState,
  input: &AvatarInput,
  dt: f64,
) -> Result<AvatarState, RulesError> {
  let dt = frame_length(dt);
  let ts = world.manifest.tile_size_meters;
  let sea_level = world.manifest.sea_level;
  let length = hypot(input.intent_x, input.intent_y);
  let mut next = AvatarState {
    speed: 0.0,
    notice_left: state.notice_left - dt,
    ..*state
  };

  if next.notice_left <= 0.0 {
    next.notice = Notice::None;
  }

  if length > 0.0 {
    let yaw = input.camera_yaw;
    let dir_x = (-sin(yaw) * input.intent_y + cos(yaw) * input.intent_x) / length;
    let dir_z = (-cos(yaw) * input.intent_y - sin(yaw) * input.intent_x) / length;
    let multiplier = speed_multiplier(world, state.x, state.y)?;
    let speed = match (state.flying, input.running) {
      (true, true) => FLY_BOOST_SPEED,
      (true, false) => FLY_SPEED,
      (false, true) => RUN_SPEED * multiplier * state.grade,
      (false, false) => WALK_SPEED * multiplier * state.grade,
    };
    let stride = speed * dt;
    let mut moved = if state.flying {
      Spot {
        x: state.x + dir_x * stride,
        y: state.y + dir_z * stride,
      }
    } else {
      world.collision.step(
        world.sampler,
        state.x,
        state.y,
        dir_x * stride,
        dir_z * stride,
      )
    };
    let run = hypot(moved.x - state.x, moved.y - state.y) * ts;
    let from = world
      .collision
      .footing_at(world.sampler, &world.sea, state.x, state.y);
    let to = world
      .collision
      .footing_at(world.sampler, &world.sea, moved.x, moved.y);
    // Only the ground slopes. A floe and a deck are level, and getting onto or off one
    // (from the shallows onto the ice, from the ice onto the side of a bridge) is a step
    // up or down however short the stride that takes it, not a slope.
    let on_the_ground = from.surface == Surface::Ground && to.surface == Surface::Ground;
    let rise = if state.flying || state.swimming || run < SHORTEST_RUN || !on_the_ground {
      0.0
    } else {
      (to.height - from.height) * ts / run
    };

    // Climbing is slow and coming down is quick, and a slope too steep to stand on can't
    // be climbed at all.
    next.grade += (min(
      FASTEST_GRADE,
      max(SLOWEST_GRADE, 1.0 - rise * GRADE_PER_SLOPE),
    ) - state.grade)
      * min(1.0, dt * GRADE_RATE);

    if rise > MAX_CLIMB {
      moved = Spot {
        x: state.x,
        y: state.y,
      };
      next.notice = Notice::TooSteep;
      next.notice_left = NOTICE_SECONDS;
    }

    let target = atan2(dir_x, dir_z);
    let turn = atan2(sin(target - state.heading), cos(target - state.heading));

    // The distance covered over the time it took. In a frame of no length no time passed
    // and nothing moved, which measures no speed: it stays what it was.
    next.speed = if dt > 0.0 {
      hypot(moved.x - state.x, moved.y - state.y) / dt
    } else {
      state.speed
    };
    next.x = moved.x;
    next.y = moved.y;
    next.heading += turn * min(1.0, dt * TURN_RATE);
  }

  let footing = world
    .collision
    .footing_at(world.sampler, &world.sea, next.x, next.y);
  let ground = footing.height;
  // Where the sea's surface stands here and now: the tide and the swell carry it above
  // and below mean sea level, and a swimmer floats in it, not at the mean.
  let rise = world.sea.rise_at(next.x * ts, next.y * ts);
  let surface = sea_level * ts + rise;
  let afloat = surface - FLOAT_DEPTH;

  next.swimming = !next.flying && ground * ts < afloat - SWIM_MARGIN;

  // A swimmer goes down while diving and drifts back up to the surface otherwise.
  next.dive = if next.swimming {
    let sinking = if input.depth > 0.0 {
      DIVE_RATE
    } else {
      DRIFT_UP_RATE + input.depth * RISE_RATE
    };

    min(afloat - ground * ts, max(0.0, state.dive + sinking * dt))
  } else {
    0.0
  };

  let wanted = if next.flying {
    max(ground, sea_level) * ts + FLY_CLEARANCE
  } else if next.swimming {
    afloat - next.dive
  } else {
    ground * ts
  };
  let settle = if next.flying {
    FLIGHT_SETTLE_RATE
  } else {
    GROUND_SETTLE_RATE
  };
  let head_under = if next.swimming {
    HEAD_UNDER_SWIMMING
  } else {
    HEAD_UNDER_STANDING
  };

  // What the water bears, a swimmer clear of the bed or someone on a floe, it carries up
  // and down as it moves: the avatar's height follows where it should be from where the
  // water has now put it, so it rides the swell instead of trailing after it.
  let borne = !next.flying
    && ((next.swimming && next.dive < afloat - ground * ts) || footing.surface == Surface::Ice);

  if borne && state.borne_before {
    next.altitude += rise - state.rise_before;
  }

  next.rise_before = rise;
  next.borne_before = borne;
  next.altitude += (wanted - next.altitude) * min(1.0, dt * settle);
  next.submerged = next.altitude < surface - head_under;

  Ok(next)
}
