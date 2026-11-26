//! The camera kept inside the room the avatar is in.

use models::Vec3;
use rules::CameraView;
use world::js_number::hypot;

use super::near_buildings::NearBuilding;
use crate::land::Walker;

/// How far the camera is kept from a room's walls and ceiling, in meters. The picture's
/// near plane is 0.5 m off (`NEAR_METERS` in `render/src/camera/camera.rs`) and its
/// corners, for a view 45 degrees tall and 16 wide to 9 tall, are 0.66 m from the
/// camera; nearer a wall than that, the wall is cut away and the outdoors shows through.
const CAMERA_CLEAR: f64 = 0.66;

/// How far behind the avatar the camera has closed to as the avatar reaches a door, in
/// meters: an arm's length and a half, near enough to follow it through a doorway
/// without a wall between them.
const AT_THE_DOOR: f64 = 2.0;

/// How far from a door the camera begins to close in, in meters: a little over a
/// second's walk (5 m a second), so it has drawn in by the time the avatar is through.
const CLOSES_FROM: f64 = 8.0;

/// How quickly the camera's distance follows where it should be, per second: it is
/// within a tenth of it in a third of a second. Same value as the zoom's own glide,
/// `dt * 8` in main.js.
const GLIDE_RATE: f64 = 8.0;

/// The camera that follows the avatar, held inside the room the avatar is in.
///
/// The rig (`rules::CameraRig`) knows the ground and nothing of walls. This takes the
/// view it gives and brings the camera in along its own line of sight: all the way into
/// the room's own box while the avatar is in a room, so that no wall, partition or
/// ceiling comes between; and part of the way as the avatar nears a door from outside,
/// so that going in is a glide and not a jump, and coming out the camera draws back as
/// smoothly. The view looks the way the rig aimed it throughout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IndoorCamera {
  /// The share of the rig's own distance the camera is at: 1 when nothing holds it in.
  share: f64,
}

impl Default for IndoorCamera {
  fn default() -> Self {
    Self { share: 1.0 }
  }
}

/// The room box someone at `eyes` is in, if they are in one of `building`'s rooms: its
/// least and greatest corners in the building's own space, heights in meters above the
/// sea, each face brought in by [`CAMERA_CLEAR`] (a room narrower than twice that keeps
/// its middle).
fn room_box(building: &NearBuilding, eyes: [f64; 3], feet: f64) -> Option<(Vec3, Vec3)> {
  let plan = &building.plan;
  let storey = building.storey_at(feet, Walker::AVATAR.knee)?;
  let local = building.local(eyes[0], eyes[2]);
  let (west, east, north, south) = plan.interior(storey);
  let within = if plan.footprint.is_round() {
    hypot(local.x, local.z) < east
  } else {
    local.x > west && local.x < east && local.z > north && local.z < south
  };
  let floor = building.place[1] + plan.floor_level(storey);

  // Above this storey's ceiling is another floor, or the roof: not in this room.
  if !within || feet > floor + plan.headroom(storey) {
    return None;
  }

  let (west, east, north, south) = plan
    .rooms
    .iter()
    .find(|room| room.storey == storey && room.holds(local.x, local.z))
    .map_or((west, east, north, south), |room| {
      (room.west, room.east, room.north, room.south)
    });
  let span = |low: f64, high: f64| {
    if high - low > CAMERA_CLEAR * 2.0 {
      (low + CAMERA_CLEAR, high - CAMERA_CLEAR)
    } else {
      (f64::midpoint(low, high), f64::midpoint(low, high))
    }
  };
  let ((west, east), (north, south), (low, high)) = (
    span(west, east),
    span(north, south),
    span(floor, floor + plan.headroom(storey)),
  );

  Some((Vec3::new(west, low, north), Vec3::new(east, high, south)))
}

/// How far along the way from `from` toward `from + way` a point may go and stay
/// between `low` and `high` on every axis, as a share of the way, 0–1. `from` is inside.
fn share_inside(from: Vec3, way: Vec3, low: Vec3, high: Vec3) -> f64 {
  [
    (from.x, way.x, low.x, high.x),
    (from.y, way.y, low.y, high.y),
    (from.z, way.z, low.z, high.z),
  ]
  .into_iter()
  .map(|(at, by, low, high)| {
    if by > 0.0 {
      (high - at) / by
    } else if by < 0.0 {
      (low - at) / by
    } else {
      1.0
    }
  })
  .fold(1.0, f64::min)
  .max(0.0)
}

/// The share of the rig's distance the camera closes to because the avatar, outside, is
/// near a door of one of `buildings`: 1 when none is within [`CLOSES_FROM`].
fn share_by_a_door(buildings: &[NearBuilding], eyes: [f64; 3], feet: f64, distance: f64) -> f64 {
  let mut share: f64 = 1.0;

  for building in buildings {
    let local = building.local(eyes[0], eyes[2]);

    for opening in building.plan.entrances() {
      let Some(frame) = building.plan.opening_frame(opening) else {
        continue;
      };
      let level = (building.place[1] + frame.origin.y - feet).abs() < Walker::AVATAR.height;
      let away = hypot(frame.origin.x - local.x, frame.origin.z - local.z);

      if level && away < CLOSES_FROM && distance > AT_THE_DOOR {
        let wanted = AT_THE_DOOR + (distance - AT_THE_DOOR) * away / CLOSES_FROM;

        share = share.min(wanted / distance);
      }
    }
  }

  share
}

impl IndoorCamera {
  /// The view for this frame: `view` as the rig gave it, following `eyes` (meters east,
  /// above the sea and south) of an avatar whose feet are `feet` meters above the sea,
  /// brought in as `buildings` require. `dt` is the frame's length in seconds; through
  /// the avatar's own eyes (`first_person`) the camera is only kept clear of the walls.
  pub fn hold(
    &mut self,
    view: CameraView,
    eyes: [f64; 3],
    feet: f64,
    buildings: &[NearBuilding],
    first_person: bool,
    dt: f64,
  ) -> CameraView {
    let room = buildings
      .iter()
      .find_map(|building| Some((building, room_box(building, eyes, feet)?)));
    // The way the rig looks, kept whatever becomes of the camera's place.
    let aim = [0, 1, 2].map(|axis| view.look_at[axis] - view.position[axis]);
    let back = [0, 1, 2].map(|axis| view.position[axis] - eyes[axis]);
    let distance = hypot(hypot(back[0], back[1]), back[2]);
    let (start, limit) = match room {
      Some((building, (low, high))) => {
        let turned = |east: f64, up: f64, south: f64| {
          let level = Vec3::new(east, 0.0, south).turned_y(-building.turn);

          Vec3::new(level.x, up, level.z)
        };
        let at = building.local(eyes[0], eyes[2]);
        // The eyes themselves, brought clear of the walls.
        let inside = Vec3::new(
          at.x.clamp(low.x, high.x),
          eyes[1].clamp(low.y, high.y),
          at.z.clamp(low.z, high.z),
        );
        let moved = Vec3::new(inside.x - at.x, 0.0, inside.z - at.z).turned_y(building.turn);

        (
          [eyes[0] + moved.x, inside.y, eyes[2] + moved.z],
          share_inside(inside, turned(back[0], back[1], back[2]), low, high),
        )
      }
      None => (eyes, 1.0),
    };
    let wanted = if room.is_some() {
      limit
    } else {
      share_by_a_door(buildings, eyes, feet, distance)
    };

    self.share += (wanted - self.share) * (dt * GLIDE_RATE).min(1.0);
    // In a room the walls are a limit, not somewhere to glide toward.
    self.share = self.share.min(limit);

    let share = if first_person { 0.0 } else { self.share };
    let position = [0, 1, 2].map(|axis| start[axis] + back[axis] * share);

    if room.is_none() && share >= 1.0 {
      return view;
    }

    CameraView {
      position,
      look_at: if first_person && room.is_none() {
        view.look_at
      } else {
        [0, 1, 2].map(|axis| position[axis] + aim[axis])
      },
    }
  }
}
