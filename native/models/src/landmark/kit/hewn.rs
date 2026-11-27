//! Hewn stone: blocks whose faces keep the marks of the pick and the weather.

use std::collections::BTreeMap;

use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading};
use crate::number::{real, whole};
use crate::shape::{Shape, block, scatter};

use super::kit::Kit;

/// The most cells one edge of a hewn block is cut into: past this the block is better
/// built from several.
const MOST_CELLS: usize = 24;

/// A closed box `size` (x, y, z) standing on y = 0 over the origin, each face cut into
/// squares about `grain` metres across and every corner pushed in or out by up to
/// `depth` metres: the uneven face of stone dressed with a pick, or worn by weather.
fn hewn_block(size: [f64; 3], grain: f64, depth: f64, seed: u32) -> Shape {
  let cells = size.map(|side| whole((side / grain.max(f64::MIN_POSITIVE)).ceil()));

  hewn_cells(size, cells, depth, seed)
}

/// A hewn block as [`hewn_block`] makes, its three sides cut into the given numbers
/// of `cells` (each held from 1 to [`MOST_CELLS`]).
pub(crate) fn hewn_cells(size: [f64; 3], cells: [usize; 3], depth: f64, seed: u32) -> Shape {
  let cells = cells.map(|count| count.clamp(1, MOST_CELLS));
  let mut shape = Shape::new();
  let mut known: BTreeMap<[usize; 3], u32> = BTreeMap::new();
  let middle = Vec3::new(0.0, size[1] / 2.0, 0.0);
  let mut corner = |shape: &mut Shape, at: [usize; 3]| {
    *known.entry(at).or_insert_with(|| {
      let share = |axis: usize| real(at[axis]) / real(cells[axis]) - 0.5;
      let point = Vec3::new(
        share(0) * size[0],
        (share(1) + 0.5) * size[1],
        share(2) * size[2],
      );
      let outward = (point - middle).unit_or(Vec3::Y);

      shape.point(point + outward * (depth * scatter(point, seed)))
    })
  };

  // Each axis has a low and a high face, cut along the other two.
  for axis in 0..3 {
    let (first, second) = ((axis + 1) % 3, (axis + 2) % 3);

    for high in [false, true] {
      for a in 0..cells[first] {
        for b in 0..cells[second] {
          let mut at = |da: usize, db: usize| {
            let mut place = [0; 3];

            place[axis] = if high { cells[axis] } else { 0 };
            place[first] = a + da;
            place[second] = b + db;

            corner(&mut shape, place)
          };
          let (p, q, r, s) = (at(0, 0), at(1, 0), at(1, 1), at(0, 1));

          if high {
            shape.quad(p, q, r, s);
          } else {
            shape.quad(p, s, r, q);
          }
        }
      }
    }
  }

  shape
}

impl Kit {
  /// Adds a block of hewn stone `size` (x, y, z) with the middle of its underside at
  /// the placement's origin: its faces dressed to `grain` metres and `depth` metres
  /// rough up close, coarser at each level, and a plain box from far off.
  pub(crate) fn hewn(
    &mut self,
    size: [f64; 3],
    frame: &Frame,
    rough: (f64, f64),
    paint: &Paint,
    seed: u32,
  ) {
    let shape = if self.is_close() {
      hewn_block(size, self.grain(rough.0), rough.1, seed)
    } else {
      block(size[0], size[1], size[2])
    };

    self.place(shape, frame, paint, Shading::Soft);
  }

  /// Adds a block of hewn stone standing square to the axes with the middle of its
  /// underside at `base`.
  pub(crate) fn hewn_at(
    &mut self,
    size: [f64; 3],
    base: Vec3,
    rough: (f64, f64),
    paint: &Paint,
    seed: u32,
  ) {
    self.hewn(size, &Frame::at(base), rough, paint, seed);
  }
}
