//! The closed forms a laid piece is built as, each on a sheet.

use crate::math::Vec3;
use crate::number::{index, real};
use crate::shape::{Shape, cuboid};

use super::face::Face;
use super::laid::Laid;
use super::loft::loft;
use super::outward::outward;

/// A box on a sheet: from `from` to `to` along it, `low` to `high` up it, and from
/// `back` to `front` out of it.
pub(in super::super) fn box_on(
  face: &Face,
  along: (f64, f64),
  up: (f64, f64),
  out: (f64, f64),
) -> Shape {
  outward(
    cuboid(
      Vec3::new(along.0, up.0, out.0),
      Vec3::new(along.1, up.1, out.1),
    )
    .bent(|point| face.at(point.x, point.y, point.z)),
  )
}

/// A laid piece as a block whose face is smaller than its bed: it stands `proud` of the
/// sheet, its edges falling back by `inset` to a bed let `bedding` into the sheet. A
/// stone with its arrises dressed off, a board with a planed edge: the fall between two
/// neighbours is the joint. Built `fine`, its sides first rise square from the sheet and
/// only then fall back, as a stone dressed with a drafted margin does.
pub(in super::super) fn pillow(
  face: &Face,
  piece: &Laid,
  inset: f64,
  proud: f64,
  bedding: f64,
  fine: bool,
) -> Shape {
  let inset = inset
    .min((piece.to - piece.from) * LARGEST_INSET)
    .min((piece.high - piece.low) * LARGEST_INSET);
  let corners = |shrink: f64, out: f64| {
    [
      (piece.from + shrink, piece.low + shrink),
      (piece.to - shrink, piece.low + shrink),
      (piece.to - shrink, piece.high - shrink),
      (piece.from + shrink, piece.high - shrink),
    ]
    .map(|(along, up)| face.at(along, up, out))
  };
  let mut rings = vec![corners(0.0, -bedding)];

  if fine {
    rings.push(corners(0.0, proud * SHOULDER_SHARE));
  }

  rings.push(corners(inset, proud));

  let mut shape = Shape::new();

  for ring in &rings {
    for &point in ring {
      shape.point(point);
    }
  }

  let last = index((rings.len() - 1) * 4);

  shape.quad(3, 2, 1, 0);
  shape.quad(last, last + 1, last + 2, last + 3);

  for ring in 0..rings.len() - 1 {
    let near = index(ring * 4);

    for corner in 0..4 {
      let next = (corner + 1) % 4;

      shape.quad(
        near + corner,
        near + next,
        near + 4 + next,
        near + 4 + corner,
      );
    }
  }

  outward(shape)
}

/// How far out of the sheet a finely built piece's sides rise square before its edges
/// fall back, as a share of how proud it stands.
const SHOULDER_SHARE: f64 = 0.45;

/// The most of a piece's width or height its edge may fall back over, as a share: under
/// half, so its face keeps some size.
const LARGEST_INSET: f64 = 0.4;

/// A bar along a sheet with the cross-section `outline`, given as (out of the sheet, up
/// it) points, from `from` to `to` along it, built in `pieces` lengths so that it
/// follows a sheet that bends.
pub(in super::super) fn bar_on(
  face: &Face,
  outline: &[(f64, f64)],
  along: (f64, f64),
  pieces: usize,
) -> Shape {
  let pieces = pieces.max(1);
  let rings: Vec<Vec<Vec3>> = (0..=pieces)
    .map(|piece| {
      let at = along.0 + (along.1 - along.0) * real(piece) / real(pieces);

      outline
        .iter()
        .map(|&(out, up)| face.at(at, up, out))
        .collect()
    })
    .collect();

  loft(&rings, outline, outline)
}
