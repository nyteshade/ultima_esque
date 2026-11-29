//! Rings of points round a bone, joined into one surface: how a body and the clothes over
//! it are lofted. A ring is a closed loop of points at one height; a loft joins one ring
//! to the next into a tube, and a panel is a sheet that wraps part of the way round.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::number::{place, real};
use crate::shape::Shape;

/// A ring of points round the vertical axis at `at`: `across` metres to the sides and
/// `depth` metres front to back, cut into `sides` steps, the first on the +x side and the
/// rest turning toward +z.
#[must_use]
pub(super) fn ring(at: Vec3, across: f64, depth: f64, sides: usize) -> Vec<Vec3> {
  (0..sides)
    .map(|step| {
      let angle = TAU * real(step) / real(sides);

      Vec3::new(
        at.x + across * angle.cos(),
        at.y,
        at.z + depth * angle.sin(),
      )
    })
    .collect()
}

/// A ring as [`ring`], pushed out by `fold` metres at each step: the soft ridges of cloth
/// that hangs in folds. `ridges` is how many folds go round the ring.
#[must_use]
pub(super) fn folded_ring(
  at: Vec3,
  across: f64,
  depth: f64,
  sides: usize,
  ridges: usize,
  fold: f64,
) -> Vec<Vec3> {
  (0..sides)
    .map(|step| {
      let angle = TAU * real(step) / real(sides);
      // The folds only push out: the ring's own size is the least the cloth comes to.
      let out = fold * (0.5 + 0.5 * (real(ridges) * angle).sin());

      Vec3::new(
        at.x + (across + out) * angle.cos(),
        at.y,
        at.z + (depth + out) * angle.sin(),
      )
    })
    .collect()
}

/// The half-width and half-depth of a profile at height `y`, in metres: `profile` is a
/// list of (height, half-width, half-depth) from the bottom up, and a height past either
/// end takes that end's own figures.
#[must_use]
pub(super) fn profile_at(profile: &[(f64, f64, f64)], y: f64) -> (f64, f64) {
  let Some(&(first_y, first_across, first_depth)) = profile.first() else {
    return (0.0, 0.0);
  };

  if y <= first_y {
    return (first_across, first_depth);
  }

  for pair in profile.windows(2) {
    let (low, high) = (pair[0], pair[1]);

    if y <= high.0 {
      let share = (y - low.0) / (high.0 - low.0).max(f64::EPSILON);

      return (
        low.1 + (high.1 - low.1) * share,
        low.2 + (high.2 - low.2) * share,
      );
    }
  }

  let last = profile[profile.len() - 1];

  (last.1, last.2)
}

/// `count` heights evenly spaced from the bottom of `profile` to its top, each with the
/// half-width and half-depth the profile gives there: the stations a loft is built at, so
/// that a coarser level of detail uses fewer of them.
#[must_use]
pub(super) fn stations(profile: &[(f64, f64, f64)], count: usize) -> Vec<(f64, f64, f64)> {
  let (Some(&(low, _, _)), Some(&(high, _, _))) = (profile.first(), profile.last()) else {
    return Vec::new();
  };
  let count = count.max(2);

  (0..count)
    .map(|step| {
      let share = real(step) / real(count - 1);
      let y = low + (high - low) * share;
      let (across, depth) = profile_at(profile, y);

      (y, across, depth)
    })
    .collect()
}

/// `count` of `profile`'s own stations, spread evenly through the list and always keeping
/// its first and last: the heights a limb is built at, so that a shoulder or a knee keeps
/// the shape the profile gives it instead of being smoothed away between evenly spaced
/// rings. A coarser level takes fewer of them.
#[must_use]
pub(super) fn profile_stations(profile: &[(f64, f64, f64)], count: usize) -> Vec<(f64, f64, f64)> {
  let count = count.clamp(2, profile.len());

  if count == profile.len() {
    return profile.to_vec();
  }

  (0..count)
    .map(|step| {
      let share = real(step) / real(count - 1);
      let at = crate::number::nearest(share * real(profile.len() - 1));

      profile[at.min(profile.len() - 1)]
    })
    .collect()
}

/// `count` of `heights`, spread evenly through the list and always keeping its first and
/// last: the rings a garment is built at, so that a coarser level uses fewer of them and
/// keeps the same outline.
#[must_use]
pub(super) fn fewest(heights: &[f64], count: usize) -> Vec<f64> {
  let count = count.clamp(2, heights.len());

  if count == heights.len() {
    return heights.to_vec();
  }

  (0..count)
    .map(|step| {
      let share = real(step) / real(count - 1);
      let at = crate::number::nearest(share * real(heights.len() - 1));

      heights[at.min(heights.len() - 1)]
    })
    .collect()
}

/// One closed surface through `rings`, bottom first, each ring the same number of points:
/// the bands between them, and a flat cap at each end when `caps` is set.
#[must_use]
pub(super) fn loft(rings: &[Vec<Vec3>], caps: bool) -> Shape {
  let mut shape = Shape::new();
  let Some(first) = rings.first() else {
    return shape;
  };
  let sides = first.len();

  if sides < 3 || rings.len() < 2 {
    return shape;
  }

  let made: Vec<Vec<u32>> = rings
    .iter()
    .map(|ring| ring.iter().map(|&point| shape.point(point)).collect())
    .collect();

  for band in 0..made.len() - 1 {
    let (lower, upper) = (&made[band], &made[band + 1]);

    for step in 0..sides {
      let next = (step + 1) % sides;

      shape.quad(lower[step], upper[step], upper[next], lower[next]);
    }
  }

  if caps {
    let bottom = &made[0];
    let top = &made[made.len() - 1];
    let low = shape.point(middle_of(&rings[0]));
    let high = shape.point(middle_of(&rings[rings.len() - 1]));

    for step in 0..sides {
      let next = (step + 1) % sides;

      shape.triangle(low, bottom[step], bottom[next]);
      shape.triangle(high, top[next], top[step]);
    }
  }

  shape
}

/// The middle of a ring: the average of its points.
fn middle_of(ring: &[Vec3]) -> Vec3 {
  let count = real(ring.len()).max(1.0);

  ring.iter().fold(Vec3::ZERO, |sum, &point| sum + point) * (1.0 / count)
}

/// A thin closed sheet through `rows`, each row a list of points running the same way
/// round the body, top row first: the sheet's two faces `thickness` metres apart, joined
/// round its four edges. A cloak, a gown's front, anything that wraps part of the way
/// round and is open at one side.
#[must_use]
pub(super) fn panel(rows: &[Vec<Vec3>], thickness: f64) -> Shape {
  let mut shape = Shape::new();
  let Some(first) = rows.first() else {
    return shape;
  };
  let across = first.len();

  if across < 2 || rows.len() < 2 {
    return shape;
  }

  let half = thickness / 2.0;
  let outward = |point: Vec3| {
    let flat = Vec3::new(point.x, 0.0, point.z);

    flat.unit_or(Vec3::X)
  };
  let mut layer = |side: f64| -> Vec<Vec<u32>> {
    rows
      .iter()
      .map(|row| {
        row
          .iter()
          .map(|&point| shape.point(point + outward(point) * (half * side)))
          .collect()
      })
      .collect()
  };
  let outer = layer(1.0);
  let inner = layer(-1.0);

  for row in 0..rows.len() - 1 {
    for column in 0..across - 1 {
      shape.quad(
        outer[row][column],
        outer[row][column + 1],
        outer[row + 1][column + 1],
        outer[row + 1][column],
      );
      shape.quad(
        inner[row][column],
        inner[row + 1][column],
        inner[row + 1][column + 1],
        inner[row][column + 1],
      );
    }
  }

  // The four edges, each a rounded turn from one face to the other: the cloth's thickness
  // seen as a roll, so that the edge shades from the face's own light round to the
  // underside's shade instead of reading as one flat dark sliver.
  let last_row = rows.len() - 1;
  let last_column = across - 1;
  let mut roll = |outer_edge: &[u32], inner_edge: &[u32], out: Vec3| {
    let mut bands: Vec<Vec<u32>> = Vec::new();

    for step in 0..=EDGE_STEPS {
      let share = real(step) / real(EDGE_STEPS);
      // A half-round bulging along `out`: the cloth turns over its own thickness.
      let bulge = (share * std::f64::consts::PI).sin() * half;

      bands.push(
        outer_edge
          .iter()
          .zip(inner_edge)
          .map(|(&a, &b)| {
            let (Some(&from), Some(&to)) = (shape.points.get(place(a)), shape.points.get(place(b)))
            else {
              return a;
            };

            shape.point(from.lerp(to, share) + out * bulge)
          })
          .collect(),
      );
    }

    for band in 0..EDGE_STEPS {
      for column in 0..outer_edge.len() - 1 {
        shape.quad(
          bands[band][column],
          bands[band][column + 1],
          bands[band + 1][column + 1],
          bands[band + 1][column],
        );
      }
    }
  };

  let down = Vec3::new(0.0, -1.0, 0.0);
  let left = Vec3::new(-1.0, 0.0, 0.0);
  let right = Vec3::new(1.0, 0.0, 0.0);
  let top: Vec<u32> = (0..across).map(|column| outer[0][column]).collect();
  let top_in: Vec<u32> = (0..across).map(|column| inner[0][column]).collect();
  let hem: Vec<u32> = (0..across).map(|column| outer[last_row][column]).collect();
  let hem_in: Vec<u32> = (0..across).map(|column| inner[last_row][column]).collect();
  let front: Vec<u32> = (0..=last_row).map(|row| outer[row][0]).collect();
  let front_in: Vec<u32> = (0..=last_row).map(|row| inner[row][0]).collect();
  let back: Vec<u32> = (0..=last_row).map(|row| outer[row][last_column]).collect();
  let back_in: Vec<u32> = (0..=last_row).map(|row| inner[row][last_column]).collect();

  roll(&top, &top_in, Vec3::ZERO);
  roll(&hem, &hem_in, down);
  roll(&front, &front_in, left);
  roll(&back, &back_in, right);

  shape
}

/// How many steps a sheet's edge is rounded over: enough that the turn from one face to the
/// other shades smoothly.
const EDGE_STEPS: usize = 4;
