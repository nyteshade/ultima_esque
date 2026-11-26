//! How one dungeon level is laid out. Mirrors `renderer/interiors/dungeon/layout.js`.

use world::js_number::to_int32;
use world::rng::{Mulberry32, hash_ints};

/// Cells along one side of a dungeon level. Same value as `GRID` in layout.js.
pub const GRID: i32 = 27;

/// What a dungeon's seed and level are hashed with to seed the level's draw. Same value
/// as the `7001` in `layoutDungeon`.
const LEVEL_SALT: i32 = 7001;

/// How many rooms the first level would have at level 0: each level has this many more
/// than its number. Same value as the `6` in `layoutDungeon`.
const ROOMS_BEFORE_LEVELS: i32 = 6;

/// How many places are tried for rooms before the level makes do with what it has. Same
/// value as the `200` in `layoutDungeon`.
const TRIES: u32 = 200;

/// The smallest a room is along either side, in cells, and how many sizes there are
/// from there up. Same values as in `layoutDungeon`.
const ROOM_LEAST: i32 = 3;
/// See [`ROOM_LEAST`].
const ROOM_SIZES: f64 = 4.0;

/// One room of a level, in cells: its corner nearest the origin and its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DungeonRoom {
  /// Its first column.
  pub x: i32,
  /// Its first row.
  pub y: i32,
  /// How many columns wide it is.
  pub w: i32,
  /// How many rows deep it is.
  pub h: i32,
}

impl DungeonRoom {
  /// The cell at the room's middle, as `(column, row)`.
  pub fn middle(&self) -> (i32, i32) {
    (self.x + self.w / 2, self.y + self.h / 2)
  }

  /// Whether another room, with a cell of rock all round it, would keep clear of this
  /// one.
  fn clear_of(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
    x + w + 1 < self.x || self.x + self.w + 1 < x || y + h + 1 < self.y || self.y + self.h + 1 < y
  }
}

/// One dungeon level's layout: rooms scattered over a grid and joined, each to the one
/// before it, by corridors that turn one corner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DungeonLayout {
  /// True for floor cells, false for rock, row by row.
  open: Vec<bool>,
  /// The rooms, in the order they are linked. The way in is in the first and the way
  /// down in the last.
  pub rooms: Vec<DungeonRoom>,
  /// The level's draw, where laying it out left it, for dressing it.
  pub rng: Mulberry32,
}

impl DungeonLayout {
  /// Lays out a level. `seed` is the dungeon's, which every level of it shares, and
  /// `level` its number, from 1. The same seed and level always give the same layout.
  pub fn new(seed: u32, level: u32) -> Self {
    let as_hashed = |value: u32| to_int32(f64::from(value));
    let mut rng = Mulberry32::new(hash_ints(&[as_hashed(seed), as_hashed(level), LEVEL_SALT]));
    let mut draw = |span: f64| to_int32((rng.next_f64() * span).floor());
    let mut rooms: Vec<DungeonRoom> = Vec::new();
    let wanted = f64::from(ROOMS_BEFORE_LEVELS) + f64::from(level);
    let mut tries = 0;

    while tries < TRIES && f64::from(u32::try_from(rooms.len()).unwrap_or(u32::MAX)) < wanted {
      let w = ROOM_LEAST + draw(ROOM_SIZES);
      let h = ROOM_LEAST + draw(ROOM_SIZES);
      let x = 1 + draw(f64::from(GRID - w - 2));
      let y = 1 + draw(f64::from(GRID - h - 2));

      if rooms.iter().all(|room| room.clear_of(x, y, w, h)) {
        rooms.push(DungeonRoom { x, y, w, h });
      }

      tries += 1;
    }

    let mut layout = Self {
      open: vec![false; cell_count()],
      rooms,
      rng,
    };

    for index in 0..layout.rooms.len() {
      let Some(room) = layout.rooms.get(index).copied() else {
        continue;
      };

      for y in room.y..room.y + room.h {
        for x in room.x..room.x + room.w {
          layout.carve(x, y);
        }
      }

      let before = index.checked_sub(1).and_then(|at| layout.rooms.get(at));

      if let Some(from) = before.map(DungeonRoom::middle) {
        let to = room.middle();

        for x in from.0.min(to.0)..=from.0.max(to.0) {
          layout.carve(x, from.1);
        }

        for y in from.1.min(to.1)..=from.1.max(to.1) {
          layout.carve(to.0, y);
        }
      }
    }

    layout
  }

  /// Whether the cell at a column and row is open floor. A cell off the level is rock.
  pub fn open_at(&self, cx: i32, cy: i32) -> bool {
    cell_index(cx, cy).is_some_and(|index| self.open.get(index).copied().unwrap_or(false))
  }

  /// Opens one cell.
  fn carve(&mut self, x: i32, y: i32) {
    if let Some(cell) = cell_index(x, y).and_then(|index| self.open.get_mut(index)) {
      *cell = true;
    }
  }
}

/// How many cells a level has.
fn cell_count() -> usize {
  usize::try_from(GRID * GRID).unwrap_or(0)
}

/// Where a cell is in the row-by-row list, or `None` for one off the level.
fn cell_index(cx: i32, cy: i32) -> Option<usize> {
  if cx < 0 || cy < 0 || cx >= GRID || cy >= GRID {
    return None;
  }

  usize::try_from(cy * GRID + cx).ok()
}
