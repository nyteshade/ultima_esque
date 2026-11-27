//! What a place's plan comes to: doors, haunts, lamps and how the camera behaves.
//! Mirrors `renderer/interiors/plan-layout.js`.

use super::furnishing::{Collider, Door, Patch, Point};
use super::room_plan::RoomPlan;
use super::room_sizes::DOOR_WIDTH;
use super::yard_sizes::GATE_WIDTH;
use world::js_number::{max, min, round, sign};

/// A thing taller than this, in meters, makes the camera rise to look over it. Same
/// value as `TALL`.
const TALL: f64 = 2.5;

/// How far round a tall thing the camera keeps above it, in meters. Same value as
/// `TALL_MARGIN`.
const TALL_MARGIN: f64 = 0.6;

/// How far above a tall thing the camera keeps, in meters. Same value as `OVER_TALL`.
const OVER_TALL: f64 = 0.8;

/// The lowest the camera comes to the floor of a place, in meters. Same value as
/// `CAMERA_FLOOR`.
const CAMERA_FLOOR: f64 = 0.4;

/// One townsperson walks the streets for each of this many square meters. Same value as
/// `GROUND_PER_PERSON`.
pub const GROUND_PER_PERSON: f64 = 700.0;

/// The most street lamps that cast light. Same value as `LIT_LAMPS`.
const LIT_LAMPS: usize = 6;

/// How far the customer's side of a stall is from its keeper, along x, in meters. Same
/// value as `CUSTOMER_X`.
const CUSTOMER_X: f64 = -0.3;

/// The same along z. Same value as `CUSTOMER_Z`.
const CUSTOMER_Z: f64 = 3.0;

/// How far a thing keeps the grass off beyond its own edge, in meters. Same value as
/// `GRASS_CLEAR`.
const GRASS_CLEAR: f64 = 0.3;

/// The least of the way from its subject a confined camera is ever drawn in to. Same
/// value as `LEAST_KEPT`.
const LEAST_KEPT: f64 = 0.12;

/// How far inside a room's walls the camera stays, in meters. Same value as
/// `CAMERA_WALL_CLEAR`.
const CAMERA_WALL_CLEAR: f64 = 0.3;

/// How many times a room's wall height the camera may rise above the floor. Same value
/// as the `1.5` in `confine`.
const CAMERA_CEILING: f64 = 1.5;

/// How far inside the gate wall and the door wall the way out is used from, and how far
/// past half the way's width it can be used from, in meters. Same values as in
/// `planLayout`.
const GATE_INSIDE: f64 = 2.5;
/// See [`GATE_INSIDE`].
const DOOR_INSIDE: f64 = 1.4;
/// See [`GATE_INSIDE`].
const GATE_REACH: f64 = 1.5;
/// See [`GATE_INSIDE`].
const DOOR_REACH: f64 = 0.8;

/// The farthest the camera may be from the avatar out of doors, the farthest in a room
/// however deep, and the share of a room's depth it may be, in meters. Same values as
/// in `planLayout`.
const YARD_CAMERA: f64 = 46.0;
/// See [`YARD_CAMERA`].
const ROOM_CAMERA: f64 = 9.0;
/// See [`YARD_CAMERA`].
const ROOM_CAMERA_SHARE: f64 = 0.55;

/// The pitch the camera starts at out of doors and in a room, in radians above level.
/// Same values as in `planLayout`.
const YARD_PITCH: f64 = 0.62;
/// See [`YARD_PITCH`].
const ROOM_PITCH: f64 = 0.7;

/// What the calling of someone who keeps a stall is. Same value as in `planLayout`.
const TRADER: &str = "trader";

/// What a place's plan comes to, besides where the avatar may stand (`StandingRoom`).
#[derive(Debug, Clone, PartialEq)]
pub struct PlanLayout {
  /// The ways out and further in, the way out first.
  pub doors: Vec<Door>,
  /// Places people have reason to go, as `(x, z)` in meters: doors, and the customer's
  /// side of any stall with someone at it.
  pub haunts: Vec<(f64, f64)>,
  /// How many townsfolk walk an open-air place; none in a room.
  pub folk: u32,
  /// The street lamps that cast light.
  pub lamps: Vec<Point>,
  /// Where smoke leaves the place's chimneys.
  pub chimneys: Vec<Point>,
  /// True where someone in the place has a bed.
  pub sleepers: bool,
  /// The farthest the camera may be from the avatar, in meters.
  pub max_distance: f64,
  /// The pitch the camera starts at, in radians above level.
  pub pitch: f64,
  /// True for an open-air place.
  outdoor: bool,
  /// Half the place's width, in meters.
  half_w: f64,
  /// Half the place's depth, in meters.
  half_d: f64,
  /// The place's wall height, in meters.
  h: f64,
  /// Floor the plan's items take up, as the plan made them.
  colliders: Vec<Collider>,
  /// Ground the plan's items cover.
  paved: Vec<Patch>,
}

impl PlanLayout {
  /// Works out what a plan comes to.
  pub fn of(plan: &RoomPlan) -> Self {
    let half_d = plan.d / 2.0;
    let way = if plan.outdoor { GATE_WIDTH } else { DOOR_WIDTH };
    let leave = Door {
      x: 0.0,
      z: half_d
        - if plan.outdoor {
          GATE_INSIDE
        } else {
          DOOR_INSIDE
        },
      r: way / 2.0 + if plan.outdoor { GATE_REACH } else { DOOR_REACH },
      to: None,
      label: "leave".to_owned(),
    };
    let mut haunts = Vec::new();

    for item in &plan.items {
      if let Some(door) = &item.door {
        haunts.push((door.x, door.z));
      }

      if let Some(person) = item.person.filter(|person| person.trade == Some(TRADER)) {
        haunts.push((person.x + CUSTOMER_X, person.z + CUSTOMER_Z));
      }
    }

    Self {
      doors: std::iter::once(leave)
        .chain(plan.items.iter().filter_map(|item| item.door.clone()))
        .collect(),
      haunts,
      folk: if plan.outdoor {
        world::js_number::to_uint32(round(plan.w * plan.d / GROUND_PER_PERSON))
      } else {
        0
      },
      lamps: plan
        .items
        .iter()
        .filter_map(|item| item.lamp)
        .take(if plan.outdoor { LIT_LAMPS } else { 0 })
        .collect(),
      chimneys: plan.items.iter().filter_map(|item| item.smoke).collect(),
      sleepers: plan
        .items
        .iter()
        .any(|item| item.person.is_some_and(|person| person.bed.is_some())),
      max_distance: if plan.outdoor {
        YARD_CAMERA
      } else {
        min(ROOM_CAMERA, plan.d * ROOM_CAMERA_SHARE)
      },
      pitch: if plan.outdoor { YARD_PITCH } else { ROOM_PITCH },
      outdoor: plan.outdoor,
      half_w: plan.w / 2.0,
      half_d,
      h: plan.h,
      colliders: plan.colliders(),
      paved: plan.items.iter().filter_map(|item| item.paved).collect(),
    }
  }

  /// Whether no grass grows at a point, in meters: on or beside paving, or under
  /// something that stands there.
  pub fn covered(&self, x: f64, z: f64) -> bool {
    self
      .paved
      .iter()
      .any(|patch| patch.reaches(x, z, GRASS_CLEAR))
      || self
        .colliders
        .iter()
        .any(|collider| collider.reaches(x, z, GRASS_CLEAR))
  }

  /// The lowest the camera may be over a point, in meters: above whatever tall thing
  /// stands there, and just off the floor elsewhere.
  pub fn clearance_at(&self, x: f64, z: f64) -> f64 {
    self
      .colliders
      .iter()
      .filter_map(|collider| collider.h.filter(|h| *h > TALL).map(|h| (collider, h)))
      .find(|(collider, _)| collider.reaches(x, z, TALL_MARGIN))
      .map_or(CAMERA_FLOOR, |(_, h)| h + OVER_TALL)
  }

  /// Gives the place a camera at `position`, looking at `focus`, is drawn in to along
  /// its line of sight so that it stays inside a roofed room; out of doors it stays
  /// where it is. Both are `[x, y, z]` in meters.
  pub fn confine(&self, position: [f64; 3], focus: [f64; 3]) -> [f64; 3] {
    if self.outdoor {
      return position;
    }

    let limits = [
      (
        position[0] - focus[0],
        focus[0],
        self.half_w - CAMERA_WALL_CLEAR,
      ),
      (
        position[2] - focus[2],
        focus[2],
        self.half_d - CAMERA_WALL_CLEAR,
      ),
      (position[1] - focus[1], focus[1], self.h * CAMERA_CEILING),
    ];
    let mut keep = 1.0;

    for (step, from, limit) in limits {
      if (from + step).abs() > limit && step != 0.0 {
        keep = min(keep, max(0.0, (sign(step) * limit - from) / step));
      }
    }

    let kept = max(LEAST_KEPT, keep);

    // The same sums as three.js's `Vector3.lerpVectors(focus, position, kept)`.
    [
      focus[0] + (position[0] - focus[0]) * kept,
      focus[1] + (position[1] - focus[1]) * kept,
      focus[2] + (position[2] - focus[2]) * kept,
    ]
  }
}
