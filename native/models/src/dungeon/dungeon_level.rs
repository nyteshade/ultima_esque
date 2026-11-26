//! One level of a dungeon: its layout, what lies about in it and where it can be walked.

use rules::interiors::dungeon::{CELL, DEPTH, DungeonLayout, GRID, WALL_HEIGHT, cell_to_meters};

use crate::furniture::Piece;
use crate::model::Collider;
use crate::number::{real, whole};

use super::dungeon_kind::DungeonKind;

/// How near a way in or a way down nothing is left lying, in metres. Same value as the
/// `4.5` in `renderer/interiors/dungeon/dungeon.js`.
const CLEAR_OF_WAYS: f64 = 4.5;

/// How close to something solid the middle of a walker may come, in metres: the
/// avatar's radius in the game's own collision.
const WALKER_RADIUS: f64 = rules::interiors::AVATAR_RADIUS;

/// Spacing of the points a level is walked at, in metres. Its ways are a whole cell
/// (4 m) wide, so a fifth of a metre finds every one.
const WALK_STEP: f64 = 0.2;

/// The least share of a level's open floor that must be reachable from where a walker
/// appears: over nine tenths, as in a building.
const LEAST_REACH: f64 = 0.9;

/// One thing lying in a dungeon and where.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strewn {
  /// The thing.
  pub piece: Piece,
  /// Its middle: metres east of the level's middle.
  pub x: f64,
  /// Its middle: metres south of the level's middle.
  pub z: f64,
}

/// One level of a dungeon. The layout is the one the rules walk
/// (`rules::interiors::dungeon::DungeonLayout`, the port of
/// `renderer/interiors/dungeon/layout.js`): rooms on a 27 by 27 grid of 4 m cells joined
/// by corridors. Measures are metres from the middle of the level; the floor is y = 0.
#[derive(Debug, Clone, PartialEq)]
pub struct DungeonLevel {
  /// What the dungeon is cut from.
  pub kind: DungeonKind,
  /// The level's number, from 1.
  pub level: u32,
  /// Which cells are open, and the rooms.
  pub layout: DungeonLayout,
  /// The way up, where a walker appears, as (x, z).
  pub way_in: (f64, f64),
  /// The way down (or, on the deepest level, where the chest stands), as (x, z).
  pub way_down: (f64, f64),
  /// What lies about.
  pub strewn: Vec<Strewn>,
}

impl DungeonLevel {
  /// Level `level` (from 1) of the dungeon with this `seed`. The same seed and level
  /// always give the same level. What lies about is drawn as the browser version draws
  /// it (a few things in each room but the first and the last, none near the ways), but
  /// a thing is only left where the level can still be walked: nothing ever stands
  /// where a walker appears or cuts a room off.
  #[must_use]
  pub fn new(kind: DungeonKind, seed: u32, level: u32) -> Self {
    let layout = DungeonLayout::new(seed, level);
    let mut rng = layout.rng.clone();
    let middle_of = |at: Option<&rules::interiors::dungeon::DungeonRoom>| {
      at.map_or((0.0, 0.0), |room| {
        let (column, row) = room.middle();

        (
          cell_to_meters(f64::from(column)),
          cell_to_meters(f64::from(row)),
        )
      })
    };
    let (way_in, way_down) = (
      middle_of(layout.rooms.first()),
      middle_of(layout.rooms.last()),
    );
    let rooms = layout.rooms.clone();
    let mut made = Self {
      kind,
      level,
      layout,
      way_in,
      way_down,
      strewn: Vec::new(),
    };

    if level >= DEPTH {
      made.strewn.push(Strewn {
        piece: Piece::Chest,
        x: way_down.0,
        z: way_down.1,
      });
    }

    for (at, room) in rooms.iter().enumerate() {
      // The draws follow dungeon.js: one for the room's torch, one for how many things
      // lie in it, then four for each thing's place and one for what it is.
      let _torch = rng.next_f64();
      let ends = at == 0 || at + 1 == rooms.len();
      let pieces = if ends {
        1
      } else {
        1 + whole(rng.next_f64() * 3.0)
      };

      for _ in 0..pieces {
        let column = f64::from(room.x) + (rng.next_f64() * f64::from(room.w)).floor();
        let row = f64::from(room.y) + (rng.next_f64() * f64::from(room.h)).floor();
        let x = cell_to_meters(column) + (rng.next_f64() - 0.5) * 2.0;
        let z = cell_to_meters(row) + (rng.next_f64() - 0.5) * 2.0;
        let clear = [way_in, way_down]
          .iter()
          .all(|way| (way.0 - x).hypot(way.1 - z) > CLEAR_OF_WAYS);

        if clear {
          let dress = kind.dress();
          let piece = dress[whole(rng.next_f64() * real(dress.len())).min(dress.len() - 1)];

          made.strewn.push(Strewn { piece, x, z });

          if !made.can_be_walked() {
            made.strewn.pop();
          }
        }
      }
    }

    made
  }

  /// True when the point (`x`, `z`) is in rock.
  #[must_use]
  pub fn solid(&self, x: f64, z: f64) -> bool {
    let cell = |metres: f64| (metres / CELL + f64::from(GRID) / 2.0).floor();
    let (column, row) = (cell(x), cell(z));
    let inside = column >= 0.0 && row >= 0.0 && column < f64::from(GRID) && row < f64::from(GRID);

    !(inside && self.layout.open_at(to_cell(column), to_cell(row)))
  }

  /// Where the things lying about block a walker.
  #[must_use]
  pub fn colliders(&self) -> Vec<Collider> {
    self
      .strewn
      .iter()
      .filter_map(|strewn| {
        strewn
          .piece
          .collider()
          .map(|collider| collider.placed(0.0, crate::math::Vec3::new(strewn.x, 0.0, strewn.z)))
      })
      .collect()
  }

  /// True when a walker's middle cannot be at (`x`, `z`): within a walker's radius of
  /// rock or of something lying about.
  #[must_use]
  pub fn blocked(&self, x: f64, z: f64) -> bool {
    let near_rock = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (0.0, 0.0)]
      .iter()
      .any(|&(dx, dz)| self.solid(x + dx * WALKER_RADIUS, z + dz * WALKER_RADIUS));

    near_rock
      || self
        .colliders()
        .iter()
        .any(|collider| collider.blocks(x, z, WALKER_RADIUS))
  }

  /// The share of the level's open floor that can be walked to from the way in, 0–1,
  /// and whether the way down is among it.
  #[must_use]
  pub fn reach(&self) -> (f64, bool) {
    let side = whole(f64::from(GRID) * CELL / WALK_STEP);
    let half = f64::from(GRID) * CELL / 2.0;
    let point = |at: usize| -half + (real(at) + 0.5) * WALK_STEP;
    let cell = |metres: f64| whole((metres + half) / WALK_STEP).min(side - 1);
    let colliders = self.colliders();
    let open: Vec<bool> = (0..side * side)
      .map(|at| {
        let (x, z) = (point(at % side), point(at / side));
        let near_rock = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (0.0, 0.0)]
          .iter()
          .any(|&(dx, dz)| self.solid(x + dx * WALKER_RADIUS, z + dz * WALKER_RADIUS));

        !near_rock
          && !colliders
            .iter()
            .any(|collider| collider.blocks(x, z, WALKER_RADIUS))
      })
      .collect();
    let mut reached = vec![false; open.len()];
    let start = cell(self.way_in.0) + cell(self.way_in.1) * side;
    let mut queue = Vec::new();

    if open[start] {
      reached[start] = true;
      queue.push(start);
    }

    while let Some(at) = queue.pop() {
      let (column, row) = (at % side, at / side);
      let near = [
        (column > 0).then(|| at - 1),
        (column + 1 < side).then(|| at + 1),
        (row > 0).then(|| at - side),
        (row + 1 < side).then(|| at + side),
      ];

      for next in near.into_iter().flatten() {
        if open[next] && !reached[next] {
          reached[next] = true;
          queue.push(next);
        }
      }
    }

    let total = open.iter().filter(|&&open| open).count();
    let got = reached.iter().filter(|&&reached| reached).count();
    let down = reached[cell(self.way_down.0) + cell(self.way_down.1 + WAY_DOWN_APPROACH) * side];

    (
      if total == 0 {
        0.0
      } else {
        real(got) / real(total)
      },
      down,
    )
  }

  /// True when nothing stands where a walker appears, at least [`LEAST_REACH`] of the
  /// open floor can be walked to from there, and the way down is among it.
  #[must_use]
  pub fn can_be_walked(&self) -> bool {
    let (share, down) = self.reach();

    !self.blocked(self.way_in.0, self.way_in.1) && share >= LEAST_REACH && down
  }

  /// Height of the dungeon's roof above its floor, in metres.
  #[must_use]
  pub fn height(&self) -> f64 {
    WALL_HEIGHT
  }
}

/// How far south of the way down a walker stands to reach it, in metres: on the deepest
/// level a chest stands on the spot itself.
const WAY_DOWN_APPROACH: f64 = 1.2;

/// A cell's number along a side of the level as the layout takes it. The value was
/// floored and checked to lie on the grid.
fn to_cell(cell: f64) -> i32 {
  world::js_number::to_int32(cell)
}
