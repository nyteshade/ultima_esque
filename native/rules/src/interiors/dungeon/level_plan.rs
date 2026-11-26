//! The plan of one dungeon level. Mirrors `renderer/interiors/dungeon/level-plan.js`.

use super::dungeon_look::DungeonLook;
use super::layout::{DungeonLayout, DungeonRoom, GRID};
use super::level_dress::{furnish, shell};
use super::level_parts::{LevelFlag, LevelPool, LevelStep};
use crate::interiors::furnishing::furniture::chest;
use crate::interiors::furnishing::{Collider, Door, Item, ItemLight, Point};
use crate::interiors::place_key::{DungeonStyle, PlaceKey};
use crate::interiors::standing_room::AVATAR_RADIUS;
use world::js_number::to_int32;

/// Side of one dungeon cell, in meters. Same value as `CELL` in level-plan.js.
pub const CELL: f64 = 4.0;

/// Height of the dungeon's walls, in meters. Same value as `WALL_HEIGHT`.
pub const WALL_HEIGHT: f64 = 4.4;

/// How many levels a dungeon has. Same value as `DEPTH`.
pub const DEPTH: u32 = 3;

/// How near a way up or down the avatar must stand to use it, in meters. Same value as
/// `WAY_REACH`.
const WAY_REACH: f64 = 1.8;

/// How far in front of the way up the avatar appears, in meters. Same value as `ENTRY`.
const ENTRY: f64 = 1.2;

/// The most flames on a level that cast light. Same value as `LIT_FLAMES`.
const LIT_FLAMES: usize = 7;

/// How far above a wall the camera keeps, in meters. Same value as `OVER_WALL`.
const OVER_WALL: f64 = 0.8;

/// How low the camera comes over open floor, in meters. Same value as `CAMERA_FLOOR`.
const CAMERA_FLOOR: f64 = 0.4;

/// The four corners of a cell, as steps along x and z: where its four flagstones lie
/// and, at the avatar's radius, where the avatar is tried against the rock. Same order
/// as in `planLevel`.
pub(super) const CORNERS: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];

/// How far across a cave's pool may lie from the middle of its room, how far toward the
/// door it starts, its least width and length and how much more they may be, in
/// meters. Same values as in `planLevel`.
const POOL_SPREAD: f64 = 3.0;
/// See [`POOL_SPREAD`].
const POOL_FORWARD: f64 = 1.6;
/// See [`POOL_SPREAD`].
const POOL_WIDE_LEAST: f64 = 0.7;
/// See [`POOL_SPREAD`].
const POOL_WIDE_RANGE: f64 = 1.1;
/// See [`POOL_SPREAD`].
const POOL_LONG_LEAST: f64 = 0.5;
/// See [`POOL_SPREAD`].
const POOL_LONG_RANGE: f64 = 0.8;

/// The stair at the way up: how many steps, how much higher each is than the last, how
/// far behind the way up the first is and how deep each is, in meters. Same values as
/// in `planLevel`.
const STEPS: u32 = 4;
/// See [`STEPS`].
const STEP_RISE: f64 = 0.3;
/// See [`STEPS`].
const STEP_BACK: f64 = 0.6;
/// See [`STEPS`].
const STEP_DEEP: f64 = 0.5;

/// Where daylight falls down the way in: how high, and how far behind the way up, in
/// meters. Same values as in `planLevel`.
const DAYLIGHT_HEIGHT: f64 = 3.6;
/// See [`DAYLIGHT_HEIGHT`].
const DAYLIGHT_BACK: f64 = 1.0;

/// What a level's seed is multiplied by before its number is added, to seed its bats
/// and rats. Same value as the `31` in `planLevel`.
const VERMIN_SEED_PER_DUNGEON: f64 = 31.0;

/// The plan of one level of a dungeon: where its walls stand, the way up and the way
/// down (except on the deepest level, where a chest waits), and what furnishes and
/// lights it. Distances are in meters from the middle of the level.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelPlan {
  /// What the HUD calls the level.
  pub title: String,
  /// What it is made of.
  pub look: DungeonLook,
  /// Which cells are open floor, and the rooms.
  pub layout: DungeonLayout,
  /// The middle of every cell of rock that stands beside open floor, as `(x, z)`: the
  /// walls that are built.
  pub walls: Vec<(f64, f64)>,
  /// The flagstones of a built floor; none in a cave.
  pub flags: Vec<LevelFlag>,
  /// The way up, as `(x, z)`.
  pub way_in: (f64, f64),
  /// The way down, as `(x, z)`.
  pub way_down: (f64, f64),
  /// The way up, and the way down if there is one.
  pub doors: Vec<Door>,
  /// The stair at the way up, lowest step first.
  pub steps: Vec<LevelStep>,
  /// True where the way down is a pit; on the deepest level a chest stands there.
  pub pit: bool,
  /// What furnishes the level.
  pub items: Vec<Item>,
  /// A cave's pools of standing water.
  pub pools: Vec<LevelPool>,
  /// The flames that cast light.
  pub lights: Vec<ItemLight>,
  /// Where daylight falls down the way in, on the first level only.
  pub daylight: Option<Point>,
  /// Where the avatar appears on entering, as `(x, z)`.
  pub spawn: (f64, f64),
  /// The middle of each room, as `(x, z)`, where bats and rats live.
  pub dens: Vec<(f64, f64)>,
  /// What the level's bats and rats are seeded with.
  pub vermin_seed: f64,
  /// Floor the level's furnishings take up.
  colliders: Vec<Collider>,
}

/// The middle of a cell, in meters from the middle of the level, from its number along
/// one side of the level, from 0. `cellToMeters` in level-plan.js.
pub fn cell_to_meters(cell: f64) -> f64 {
  (cell - f64::from(GRID) / 2.0 + 0.5) * CELL
}

/// The number of the cell at a distance from the middle of the level, in meters, which
/// may be off the level. `metersToCell` in level-plan.js.
pub fn meters_to_cell(meters: f64) -> f64 {
  (meters / CELL + f64::from(GRID) / 2.0).floor()
}

/// The middle of a room, in meters, as `(x, z)`.
pub(super) fn center(room: &DungeonRoom) -> (f64, f64) {
  let (cx, cy) = room.middle();

  (cell_to_meters(f64::from(cx)), cell_to_meters(f64::from(cy)))
}

impl LevelPlan {
  /// Plans a level. `seed` is the dungeon's and `level` its number, from 1.
  pub fn new(style: DungeonStyle, seed: u32, level: u32) -> Self {
    let look = DungeonLook::of(style);
    let mut layout = DungeonLayout::new(seed, level);
    let (walls, flags) = shell(&layout, look.masonry, seed);
    let way_in = layout.rooms.first().map_or((0.0, 0.0), center);
    let way_down = layout.rooms.last().map_or((0.0, 0.0), center);
    let mut doors = vec![Door {
      x: way_in.0,
      z: way_in.1,
      r: WAY_REACH,
      to: None,
      label: if level == 1 {
        "climb out"
      } else {
        "go back up"
      }
      .to_owned(),
    }];
    let mut items = Vec::new();

    if level < DEPTH {
      doors.push(Door {
        x: way_down.0,
        z: way_down.1,
        r: WAY_REACH,
        to: Some(PlaceKey::Dungeon {
          style,
          seed,
          level: level + 1,
        }),
        label: "descend".to_owned(),
      });
    } else {
      items.push(chest(way_down.0, way_down.1));
    }

    furnish(&mut layout, &mut items, style, [way_in, way_down]);

    // Water stands in the low places of a cave and catches the lantern.
    let pools = if look.masonry {
      Vec::new()
    } else {
      let rooms = layout.rooms.clone();

      rooms
        .iter()
        .map(|room| {
          let spot = center(room);
          let x = spot.0 + (layout.rng.next_f64() - 0.5) * POOL_SPREAD;
          let z = spot.1 + POOL_FORWARD + layout.rng.next_f64();
          let wide = POOL_WIDE_LEAST + layout.rng.next_f64() * POOL_WIDE_RANGE;
          let long = POOL_LONG_LEAST + layout.rng.next_f64() * POOL_LONG_RANGE;

          LevelPool { x, z, wide, long }
        })
        .collect()
    };

    Self {
      title: format!("{}, level {level}", look.name),
      look,
      walls,
      flags,
      way_in,
      way_down,
      doors,
      steps: (0..STEPS)
        .map(|step| {
          let step = f64::from(step);

          LevelStep {
            at: Point::new(
              way_in.0,
              STEP_RISE / 2.0 * (step + 1.0),
              way_in.1 - STEP_BACK - step * STEP_DEEP,
            ),
            h: STEP_RISE * (step + 1.0),
          }
        })
        .collect(),
      pit: level < DEPTH,
      pools,
      lights: items
        .iter()
        .filter_map(|item| item.light)
        .take(LIT_FLAMES)
        .collect(),
      daylight: (level == 1)
        .then(|| Point::new(way_in.0, DAYLIGHT_HEIGHT, way_in.1 - DAYLIGHT_BACK)),
      spawn: (way_in.0, way_in.1 + ENTRY),
      dens: layout.rooms.iter().map(center).collect(),
      vermin_seed: f64::from(seed) * VERMIN_SEED_PER_DUNGEON + f64::from(level),
      colliders: items.iter().filter_map(|item| item.collider).collect(),
      items,
      layout,
    }
  }

  /// Whether a point, in meters, is in rock or off the level.
  pub fn solid(&self, x: f64, z: f64) -> bool {
    !self
      .layout
      .open_at(to_int32(meters_to_cell(x)), to_int32(meters_to_cell(z)))
  }

  /// Whether the avatar can't stand at a point, in meters: with any corner of the square
  /// about it in rock, or too near something that furnishes the level.
  pub fn blocked(&self, x: f64, z: f64) -> bool {
    CORNERS
      .iter()
      .any(|(sx, sz)| self.solid(x + sx * AVATAR_RADIUS, z + sz * AVATAR_RADIUS))
      || self
        .colliders
        .iter()
        .any(|collider| collider.reaches(x, z, AVATAR_RADIUS))
  }

  /// The lowest the camera may be over a point, in meters: above the walls over rock,
  /// and just off the floor elsewhere.
  pub fn clearance_at(&self, x: f64, z: f64) -> f64 {
    if self.solid(x, z) {
      WALL_HEIGHT + OVER_WALL
    } else {
      CAMERA_FLOOR
    }
  }
}
