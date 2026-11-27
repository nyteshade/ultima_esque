//! Turns one triangle into the pixels it covers.

use models::Vec3;

use crate::camera::Camera;
use crate::number::{to_f64, to_usize};

/// One corner of a triangle on its way to the picture: where the camera sees it and how
/// much of each of the triangle's three own corners it is.
#[derive(Clone, Copy)]
struct Corner {
  /// Metres right, up and into the scene from the camera.
  seen: Vec3,
  /// Its share of each corner of the triangle it came from; they sum to 1.
  shares: [f64; 3],
}

/// The corner where the edge from `a` to `b` crosses the depth `nearest`.
fn crossing(a: Corner, b: Corner, nearest: f64) -> Corner {
  let along = (nearest - a.seen.z) / (b.seen.z - a.seen.z);

  Corner {
    seen: a.seen.lerp(b.seen, along),
    shares: [0, 1, 2].map(|at| a.shares[at] + (b.shares[at] - a.shares[at]) * along),
  }
}

/// The part of a triangle no nearer than `nearest`: three or four corners, or none.
fn clipped(corners: [Corner; 3], nearest: f64) -> Vec<Corner> {
  let mut kept = Vec::with_capacity(4);

  for (at, &corner) in corners.iter().enumerate() {
    let next = corners[(at + 1) % 3];
    let (inside, next_inside) = (corner.seen.z >= nearest, next.seen.z >= nearest);

    if inside {
      kept.push(corner);
    }

    if inside != next_inside {
      kept.push(crossing(corner, next, nearest));
    }
  }

  kept
}

/// Calls `each` for every pixel of `camera`'s picture whose middle is inside the
/// triangle `corners`, with the pixel's place in the picture, its depth in metres and
/// its share of each of the three corners (true to perspective), so the caller can blend
/// whatever the corners carry.
pub(crate) fn scan(
  camera: &Camera,
  corners: [Vec3; 3],
  mut each: impl FnMut(usize, f64, [f64; 3]),
) {
  let whole = [0, 1, 2].map(|at| {
    let mut shares = [0.0; 3];

    shares[at] = 1.0;

    Corner {
      seen: camera.seen(corners[at]),
      shares,
    }
  });
  let kept = clipped(whole, camera.nearest());

  for last in 2..kept.len() {
    fill(camera, [kept[0], kept[last - 1], kept[last]], &mut each);
  }
}

/// Fills one triangle that is wholly in front of the camera.
fn fill(camera: &Camera, corners: [Corner; 3], each: &mut impl FnMut(usize, f64, [f64; 3])) {
  let [a, b, c] = corners.map(|corner| camera.landed(corner.seen));
  let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);

  if area == 0.0 || !area.is_finite() {
    return;
  }

  let span = |low: f64, high: f64, most: usize| {
    (
      to_usize(low.floor().clamp(0.0, to_f64(most))),
      to_usize(high.ceil().clamp(0.0, to_f64(most))),
    )
  };
  let (left, right) = span(a.0.min(b.0).min(c.0), a.0.max(b.0).max(c.0), camera.width);
  let (top, foot) = span(a.1.min(b.1).min(c.1), a.1.max(b.1).max(c.1), camera.height);

  for row in top..foot {
    for column in left..right {
      let (x, y) = (to_f64(column) + 0.5, to_f64(row) + 0.5);
      let wa = ((b.0 - x) * (c.1 - y) - (b.1 - y) * (c.0 - x)) / area;
      let wb = ((c.0 - x) * (a.1 - y) - (c.1 - y) * (a.0 - x)) / area;
      let wc = 1.0 - wa - wb;

      if wa < 0.0 || wb < 0.0 || wc < 0.0 {
        continue;
      }

      // Across the picture a thing's shares change evenly only once divided by depth.
      let weighted = [wa * a.2, wb * b.2, wc * c.2];
      let sum = weighted[0] + weighted[1] + weighted[2];
      let flat = [0, 1, 2].map(|at| weighted[at] / sum);
      let depth =
        flat[0] * corners[0].seen.z + flat[1] * corners[1].seen.z + flat[2] * corners[2].seen.z;
      let shares = [0, 1, 2].map(|at| {
        flat[0] * corners[0].shares[at]
          + flat[1] * corners[1].shares[at]
          + flat[2] * corners[2].shares[at]
      });

      each(row * camera.width + column, depth, shares);
    }
  }
}
