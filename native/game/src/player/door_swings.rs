//! Doors that open as the avatar comes up to them and shut behind it.

use std::collections::BTreeMap;

use world::js_number::hypot;

use super::near_buildings::NearDoor;
use crate::land::{MoverKey, SolidHit, SolidOutline, Walker};

/// How long a door takes to swing open or shut, in seconds: a door pushed open in
/// stride, not flung.
const SWING_SECONDS: f64 = 0.4;

/// A door opens for an avatar this near the middle of its leaf, in meters: the pace
/// before the door where someone stands to go in (`models::DOOR_APPROACH`, 1 m) and the
/// 2 m a walk covers while the leaf swings (5 m a second, `WALK_SPEED` of half a tile in
/// `rules/src/avatar/step.rs`, for [`SWING_SECONDS`]), so that a walker meets it open.
const OPENS_WITHIN: f64 = 3.0;

/// A leaf swung this share of its way stands clear of its doorway: at three quarters of
/// a quarter-turn swing it is 22 degrees from flat against the wall, and reaches less
/// than a walker's half width back into an opening it is a hand wider than.
const CLEAR_FROM: f64 = 0.75;

/// How far each door near the avatar has swung, from one frame to the next.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DoorSwings {
  /// How far through its swing each door that is not shut is: 0 shut, 1 open, moving
  /// evenly in time.
  through: BTreeMap<MoverKey, f64>,
}

/// A swing that starts and ends gently: how far open a leaf is, 0–1, when it is `through`
/// of the way through its swing in time (the smoothstep curve).
fn eased(through: f64) -> f64 {
  through * through * (3.0 - 2.0 * through)
}

impl DoorSwings {
  /// Moves every door on by `dt` seconds: one the avatar is near swings open, every
  /// other swings shut. The avatar's middle is `east` and `south`, in meters on the copy
  /// of the map `doors` are placed on, and its feet `feet` meters above the sea; a door
  /// on another floor is not near.
  pub fn step(&mut self, dt: f64, doors: &[NearDoor], east: f64, south: f64, feet: f64) {
    let walker = Walker::AVATAR;

    for door in doors {
      let leaf = &door.leaf;
      let level = feet + walker.height > leaf.base && feet < leaf.base + leaf.height;
      let near = level && hypot(leaf.x - east, leaf.z - south) < OPENS_WITHIN;
      let was = self.through.get(&door.key).copied().unwrap_or(0.0);
      let change = if near { dt } else { -dt } / SWING_SECONDS;
      let now = (was + change).clamp(0.0, 1.0);

      if now > 0.0 {
        self.through.insert(door.key, now);
      } else {
        self.through.remove(&door.key);
      }
    }

    // A door walked away from so far that it is no longer listed has had time to shut.
    self
      .through
      .retain(|key, _| doors.iter().any(|door| door.key == *key));
  }

  /// How far open each of `doors` stands, 0–1 of its swing, the shut ones too: what
  /// `MoverTurns::open_door` takes, which keeps a door as it was last told.
  #[must_use]
  pub fn open(&self, doors: &[NearDoor]) -> Vec<(MoverKey, f64)> {
    doors
      .iter()
      .map(|door| {
        (
          door.key,
          eased(self.through.get(&door.key).copied().unwrap_or(0.0)),
        )
      })
      .collect()
  }

  /// The door leaf that stops `walker` at a place (as [`DoorSwings::step`] takes it): one
  /// that is shut or has not yet swung clear of its doorway.
  #[must_use]
  pub fn shut_in_the_way(
    &self,
    doors: &[NearDoor],
    east: f64,
    south: f64,
    feet: f64,
    walker: &Walker,
  ) -> Option<SolidHit> {
    doors
      .iter()
      .filter(|door| {
        eased(self.through.get(&door.key).copied().unwrap_or(0.0)) < CLEAR_FROM
      })
      .map(|door| SolidOutline {
        collider: door.leaf,
        thing: None,
      })
      .find(|leaf| leaf.stops(east, south, feet, walker))
      .map(|leaf| SolidHit {
        way_out: leaf.way_out(east, south, walker.radius),
        thing: None,
        round: false,
      })
  }
}
