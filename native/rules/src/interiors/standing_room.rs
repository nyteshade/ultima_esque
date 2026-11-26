//! Where the avatar may stand in a planned place. Mirrors
//! `renderer/interiors/standing-room.js`.

use super::furnishing::Collider;
use super::room_plan::RoomPlan;
use crate::rules_error::RulesError;

/// How close to something solid the avatar's centre may come, in meters. Same value as
/// `AVATAR_RADIUS` in standing-room.js.
pub const AVATAR_RADIUS: f64 = 0.42;

/// How far inside the wall of an open-air place the avatar must stay, in meters. Same
/// value as `YARD_EDGE`.
const YARD_EDGE: f64 = 1.2;

/// How far in from the door of a roofed room the avatar appears, in meters. Same value
/// as `ROOM_ENTRY`.
const ROOM_ENTRY: f64 = 2.4;

/// How far in from the gate of an open-air place the avatar appears, in meters. Same
/// value as `YARD_ENTRY`.
const YARD_ENTRY: f64 = 5.0;

/// Where the avatar may stand in a planned place, and where it appears on entering: on
/// the centre line, a little way in from the door or gate in the wall at positive z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StandingRoom {
  /// Half the place's width along x, in meters.
  half_w: f64,
  /// Half the place's depth along z, in meters.
  half_d: f64,
  /// How far inside the walls the avatar must stay, in meters.
  edge: f64,
  /// Where the avatar appears on entering, as `(x, z)` in meters.
  pub spawn: (f64, f64),
}

impl StandingRoom {
  /// Works out the standing room of a plan.
  ///
  /// # Errors
  ///
  /// [`RulesError::SolidAtEntry`] for a plan that puts something solid where the
  /// avatar appears: an avatar that starts inside a thing can step neither way out of it.
  pub fn of(plan: &RoomPlan) -> Result<Self, RulesError> {
    let half_d = plan.d / 2.0;
    let room = Self {
      half_w: plan.w / 2.0,
      half_d,
      edge: if plan.outdoor {
        YARD_EDGE
      } else {
        AVATAR_RADIUS
      },
      spawn: (
        0.0,
        half_d - if plan.outdoor { YARD_ENTRY } else { ROOM_ENTRY },
      ),
    };

    if room.blocked(&plan.colliders(), room.spawn.0, room.spawn.1) {
      return Err(RulesError::SolidAtEntry {
        title: plan.title.to_owned(),
        x: room.spawn.0,
        z: room.spawn.1,
      });
    }

    Ok(room)
  }

  /// Whether the avatar can't stand at a point, in meters: outside the walls, or too
  /// near one of `colliders`, which are the plan's as they are now (people who are away
  /// taken out of the way).
  pub fn blocked(&self, colliders: &[Collider], x: f64, z: f64) -> bool {
    x.abs() > self.half_w - self.edge
      || z.abs() > self.half_d - self.edge
      || colliders
        .iter()
        .any(|collider| collider.reaches(x, z, AVATAR_RADIUS))
  }
}
