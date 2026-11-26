//! What stands on a dungeon level: its walls and floor, and what furnishes it.

use super::layout::{DungeonLayout, GRID};
use super::level_parts::LevelFlag;
use super::level_plan::{CELL, CORNERS, cell_to_meters};
use crate::interiors::furnishing::Item;
use crate::interiors::furnishing::furniture::{
  bones, boulder, crate_of, mushrooms, pillar, sconce, stalagmite, tomb,
};
use crate::interiors::pick::count;
use crate::interiors::place_key::DungeonStyle;
use crate::interiors::wall_spot::FACING_SOUTH;
use world::js_number::{TWO_POW_32, element, hypot, to_int32};
use world::rng::hash_ints;

/// How far from the ways up and down the furnishings keep, in meters. Same value as
/// `WAY_CLEAR` in level-plan.js.
const WAY_CLEAR: f64 = 4.5;

/// How light the most worn flagstone is, as a share of the floor's colour. Same value
/// as `FLAG_DARKEST`.
const FLAG_DARKEST: f64 = 0.82;

/// How much lighter than that the least worn one is. Same value as `FLAG_RANGE`.
const FLAG_RANGE: f64 = 0.3;

/// How many pieces more than one a middle room may be furnished with, plus one. Same
/// value as the `3` in `planLevel`.
const PIECE_CHOICES: f64 = 3.0;

/// How far a piece may stand from the middle of its cell, across, in meters. Same value
/// as the `2` in `planLevel`.
const PIECE_SPREAD: f64 = 2.0;

/// A builder of something that furnishes a dungeon, at a place in meters.
type Dress = fn(f64, f64) -> Item;

/// What caves are furnished with. Same builders, in the same order, as
/// `STYLES.cave.dress`.
const CAVE_DRESS: [Dress; 6] = [
  |x, z| stalagmite(x, z, None),
  |x, z| boulder(x, z, None),
  |x, z| mushrooms(x, z, None),
  |x, z| mushrooms(x, z, None),
  |x, z| stalagmite(x, z, None),
  bones,
];

/// What crypts are furnished with. Same builders, in the same order, as
/// `STYLES.crypt.dress`.
const CRYPT_DRESS: [Dress; 6] = [
  |x, z| pillar(x, z, None, None),
  tomb,
  bones,
  tomb,
  |x, z| crate_of(x, z, None),
  bones,
];

/// Works out which cells of rock are built as walls (those beside open floor) and, for
/// a built floor, its flagstones: four to a cell, no two quite one colour.
pub(super) fn shell(
  layout: &DungeonLayout,
  masonry: bool,
  seed: u32,
) -> (Vec<(f64, f64)>, Vec<LevelFlag>) {
  let mut walls = Vec::new();
  let mut flags = Vec::new();
  let seed = to_int32(f64::from(seed));

  for cy in 0..GRID {
    for cx in 0..GRID {
      let edge = (-1..=1).any(|dy| (-1..=1).any(|dx| layout.open_at(cx + dx, cy + dy)));
      let (x, z) = (cell_to_meters(f64::from(cx)), cell_to_meters(f64::from(cy)));

      if layout.open_at(cx, cy) && masonry {
        for (sx, sz) in CORNERS {
          let key = hash_ints(&[cx * 2 + to_int32(sx), cy * 2 + to_int32(sz), seed]);

          flags.push(LevelFlag {
            x: x + sx * CELL / 4.0,
            z: z + sz * CELL / 4.0,
            worn: FLAG_DARKEST + FLAG_RANGE * (f64::from(key) / TWO_POW_32),
          });
        }
      }

      if !layout.open_at(cx, cy) && edge {
        walls.push((x, z));
      }
    }
  }

  (walls, flags)
}

/// Puts a torch on the back wall of each room that has one to hang it on, and a piece
/// or a few of the style's furnishings in each, clear of the ways up and down.
pub(super) fn furnish(
  layout: &mut DungeonLayout,
  items: &mut Vec<Item>,
  style: DungeonStyle,
  ways: [(f64, f64); 2],
) {
  let dress = match style {
    DungeonStyle::Cave => CAVE_DRESS,
    DungeonStyle::Crypt => CRYPT_DRESS,
  };
  let rooms = layout.rooms.clone();
  let last = rooms.len().saturating_sub(1);

  for (index, room) in rooms.iter().enumerate() {
    let mut cell_in = |span: i32| to_int32((layout.rng.next_f64() * f64::from(span)).floor());
    let torch_at = room.x + cell_in(room.w);

    if !layout.open_at(torch_at, room.y - 1) {
      items.push(sconce(
        cell_to_meters(f64::from(torch_at)),
        cell_to_meters(f64::from(room.y)) - CELL / 2.0,
        FACING_SOUTH,
        Some(index % 2 == 0),
      ));
    }

    let pieces = if index == 0 || index == last {
      1
    } else {
      1 + to_int32((layout.rng.next_f64() * PIECE_CHOICES).floor())
    };

    for _ in 0..pieces {
      let mut cell_in = |span: i32| to_int32((layout.rng.next_f64() * f64::from(span)).floor());
      let cx = room.x + cell_in(room.w);
      let cy = room.y + cell_in(room.h);
      let x = cell_to_meters(f64::from(cx)) + (layout.rng.next_f64() - 0.5) * PIECE_SPREAD;
      let z = cell_to_meters(f64::from(cy)) + (layout.rng.next_f64() - 0.5) * PIECE_SPREAD;
      let clear = ways
        .iter()
        .all(|way| hypot(way.0 - x, way.1 - z) > WAY_CLEAR);

      if clear {
        let chosen = (layout.rng.next_f64() * count(dress.len())).floor();

        if let Some(build) = element(&dress, chosen) {
          items.push(build(x, z));
        }
      }
    }
  }
}
