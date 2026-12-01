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

/// The camera looks at the avatar's eyes while it is at least this far from them, in
/// meters, and the way the rig aimed it when it is nearer: a line of sight shorter than
/// the near plane's 0.5 m has no direction worth the name.
const AIMS_FROM: f64 = 0.5;

/// A camera nearer the avatar's eyes than this, in meters, has the back of its head
/// across the picture: the head is 0.25 m through and the near plane 0.5 m off, and
/// what is left of the figure at twice that is a pair of shoulders. The figure is then
/// not drawn, as through its own eyes.
const CROWDED_WITHIN: f64 = 1.0;

/// The room the camera wants behind the avatar in a room, in meters: under this, it swings
/// round the avatar toward where the room is deeper. Held only in along its line of sight,
/// an avatar with its back to a wall had the camera in the wall behind it and its own
/// figure hidden, and a room read as a slot.
const ROOMY: f64 = 2.5;

/// How much more room a turn must find before the camera swings for it, in meters: half
/// a meter, so it does not hunt between two sides nearly alike.
const WORTH_SWINGING: f64 = 0.5;

/// How much room a turn of a radian costs against staying, in meters: the camera prefers
/// the nearest side that has room to the far side that has a little more.
const ROOM_PER_RADIAN: f64 = 0.4;

/// The turns tried, in steps of this many degrees each way round the avatar, and how many
/// steps each way: twelve of fifteen degrees, all the way round.
const SWING_STEP_DEGREES: f64 = 15.0;
/// See [`SWING_STEP_DEGREES`].
const SWING_STEPS: i32 = 12;

/// How quickly the camera swings to the turn it wants, per second: most of the way in
/// half a second.
const SWING_RATE: f64 = 4.0;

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
  /// Whether the walls have brought the camera so near the avatar's eyes that the
  /// figure would fill the picture.
  crowded: bool,
  /// Whether the avatar is in a room, and the camera held inside it, under a roof.
  inside: bool,
  /// How far the rig's orbit should turn this frame to find room, in radians: the way its
  /// own angle grows.
  swing: f64,
}

impl Default for IndoorCamera {
  fn default() -> Self {
    Self {
      share: 1.0,
      crowded: false,
      inside: false,
      swing: 0.0,
    }
  }
}

/// The room box someone at `eyes` is in, if they are in one of `building`'s rooms: its
/// least and greatest corners in the building's own space, heights in meters above the
/// sea, each face brought in by [`CAMERA_CLEAR`] (a room narrower than twice that keeps
/// its middle).
fn room_box(building: &NearBuilding, eyes: [f64; 3], feet: f64) -> Option<(Vec3, Vec3)> {
  let plan = &building.plan;
  let storey = building.storey_inside(eyes[0], eyes[2], feet, Walker::AVATAR.knee)?;
  let local = building.local(eyes[0], eyes[2]);
  let (west, east, north, south) = plan.interior(storey);
  let floor = building.place[1] + plan.floor_level(storey);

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
/// between the walls at `low` and `high`, as a share of the way, 0–1. `from` is inside.
/// Heights are not held here: under a low ceiling the camera comes down, not in.
fn share_inside(from: Vec3, way: Vec3, low: Vec3, high: Vec3) -> f64 {
  [
    (from.x, way.x, low.x, high.x),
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

/// The turn of the camera's orbit, in radians the way the rig's angle grows, that gives it
/// the most room behind the avatar (`room_at` a turn, in meters, against `here` where it
/// is and `distance` the most it wants), preferring small turns: nothing where it has
/// [`ROOMY`] already or no turn finds [`WORTH_SWINGING`] more. `way` is the way it is
/// already swinging, 1 or -1, which it keeps to; 0 lets it turn either way.
fn roomier_turn(room_at: impl Fn(f64) -> f64, here: f64, distance: f64, way: f64) -> f64 {
  if here >= ROOMY.min(distance) {
    return 0.0;
  }

  let (turn, room) = (-SWING_STEPS..=SWING_STEPS)
    .filter(|step| way == 0.0 || *step == 0 || f64::from(*step).signum() == way)
    .map(|step| {
      let turn = (f64::from(step) * SWING_STEP_DEGREES).to_radians();

      (turn, room_at(turn))
    })
    .max_by(|a, b| {
      (a.1 - ROOM_PER_RADIAN * a.0.abs()).total_cmp(&(b.1 - ROOM_PER_RADIAN * b.0.abs()))
    })
    .unwrap_or((0.0, here));

  if room > here + WORTH_SWINGING {
    turn
  } else {
    0.0
  }
}

/// How far inside a doorway's jambs and head the line of sight must pass for the camera
/// to look in through it, in meters: a hand's breadth, the depth of the frame's own rebate.
const JAMB_CLEAR: f64 = 0.1;

/// Whether the straight line from `eyes` to `camera` (meters east, above the sea and
/// south) leaves `building` through one of its outside doorways: the camera is still
/// outside, looking in through the door at an avatar that has just gone in.
fn through_a_doorway(building: &NearBuilding, eyes: [f64; 3], camera: [f64; 3]) -> bool {
  let local = |point: [f64; 3]| {
    let level = building.local(point[0], point[2]);

    Vec3::new(level.x, point[1] - building.place[1], level.z)
  };
  let (from, to) = (local(eyes), local(camera));

  building.plan.entrances().any(|opening| {
    let Some(frame) = building.plan.opening_frame(opening) else {
      return false;
    };
    // How far outside the wall's middle each end is.
    let (inside, outside) = (
      (from - frame.origin).dot(frame.z),
      (to - frame.origin).dot(frame.z),
    );

    if inside >= 0.0 || outside <= 0.0 {
      return false;
    }

    let crossing = from + (to - from) * (inside / (inside - outside)) - frame.origin;

    crossing.dot(frame.x).abs() < opening.width / 2.0 - JAMB_CLEAR
      && crossing.y > 0.0
      && crossing.y < opening.height - JAMB_CLEAR
  })
}

impl IndoorCamera {
  /// Whether the walls of the room have brought the camera so near the avatar that its
  /// figure should not be drawn this frame.
  #[must_use]
  pub fn crowded(&self) -> bool {
    self.crowded
  }

  /// How far the rig's orbit should turn round the avatar for the room it wants, in radians
  /// the way the rig's own angle grows: nothing out of doors, through the avatar's eyes,
  /// or where there is room enough already.
  #[must_use]
  pub fn swing(&self) -> f64 {
    self.swing
  }

  /// Whether the avatar was in a room at the last frame, and the camera with it: under a
  /// roof, where no rain falls and the sky is out of sight.
  #[must_use]
  pub fn inside(&self) -> bool {
    self.inside
  }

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
    // The way the rig looks, kept whatever becomes of the camera's place.
    let aim = [0, 1, 2].map(|axis| view.look_at[axis] - view.position[axis]);
    let back = [0, 1, 2].map(|axis| view.position[axis] - eyes[axis]);
    let distance = hypot(hypot(back[0], back[1]), back[2]);
    let by_a_door = share_by_a_door(buildings, eyes, feet, distance);
    // Where the camera would be if only the doors drew it in.
    let glided = self.share + (by_a_door - self.share) * (dt * GLIDE_RATE).min(1.0);
    let outside = [0, 1, 2].map(|axis| eyes[axis] + back[axis] * glided);
    // The room the avatar is in, unless the camera is still outside looking in after it
    // through the door it went in by: then it follows it through the doorway.
    let room = buildings
      .iter()
      .find_map(|building| Some((building, room_box(building, eyes, feet)?)))
      .filter(|(building, _)| first_person || !through_a_doorway(building, eyes, outside));
    // The heights the camera is kept between: a room's floor and ceiling.
    let heights = room.map(|(_, (low, high))| (low.y, high.y));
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

        let limit = share_inside(inside, turned(back[0], back[1], back[2]), low, high);

        self.swing = if first_person {
          0.0
        } else {
          let room_at = |turn: f64| {
            let (sin, cos) = turn.sin_cos();
            let (east, south) = (back[0] * cos + back[2] * sin, back[2] * cos - back[0] * sin);

            share_inside(inside, turned(east, back[1], south), low, high) * distance
          };

          // Once it has begun to swing one way, it keeps to that way until it has room:
          // two sides nearly alike would otherwise each win every other frame, and it
          // would stand still between them.
          roomier_turn(room_at, limit * distance, distance, self.swing.signum())
            * (dt * SWING_RATE).min(1.0)
        };

        ([eyes[0] + moved.x, inside.y, eyes[2] + moved.z], limit)
      }
      None => {
        self.swing = 0.0;

        (eyes, 1.0)
      }
    };
    let wanted = if room.is_some() { limit } else { by_a_door };

    self.inside = room.is_some();

    self.share += (wanted - self.share) * (dt * GLIDE_RATE).min(1.0);
    // In a room the walls are a limit, not somewhere to glide toward.
    self.share = self.share.min(limit);

    let share = if first_person { 0.0 } else { self.share };
    let mut position = [0, 1, 2].map(|axis| start[axis] + back[axis] * share);

    if room.is_none() && share >= 1.0 {
      self.crowded = false;

      return view;
    }

    if let Some((low, high)) = heights {
      position[1] = position[1].clamp(low, high);
    }

    let away = hypot(
      hypot(position[0] - start[0], position[1] - start[1]),
      position[2] - start[2],
    );

    self.crowded = !first_person && away < CROWDED_WITHIN;

    CameraView {
      position,
      look_at: if first_person && room.is_none() {
        view.look_at
      } else if !first_person && away >= AIMS_FROM {
        start
      } else {
        [0, 1, 2].map(|axis| position[axis] + aim[axis])
      },
    }
  }
}
