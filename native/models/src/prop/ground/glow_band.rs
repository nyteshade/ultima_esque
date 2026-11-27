//! A face of a skin parted into rock and the bands of glow along the cracks that cross
//! it: how the ember rock shows its cracks on a skin too coarse to cut them.

use crate::math::Vec3;
use crate::number::real;
use crate::shape::Shape;

/// A place on one face, as its weights on the face's three corners (they add to one).
type Weights = [f64; 3];

/// A flat piece of a face, its corners in order round it.
type Piece = Vec<Weights>;

/// Adds the face with `corners` to `rock` and `glow`, parted along each crack that
/// crosses it: `offsets` holds, for each crack, how far each corner lies from its line
/// (signed, in radians round the stone), and the face glows wherever that, taken
/// evenly across the face, is within `half_width` of nothing. The bands are as fine as
/// the cracks however large the face, and meet the bands of the faces beside it along
/// their shared edges.
pub(super) fn part_face(
  corners: [Vec3; 3],
  offsets: &[[f64; 3]],
  half_width: f64,
  rock: &mut Shape,
  glow: &mut Shape,
) {
  let mut stone: Vec<Piece> = vec![vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]];
  let mut lit: Vec<Piece> = Vec::new();

  for along in offsets {
    let beyond = along.iter().all(|&off| off >= half_width);
    let short = along.iter().all(|&off| off <= -half_width);

    if beyond || short {
      continue;
    }

    let off = |at: &Weights| at[0] * along[0] + at[1] * along[1] + at[2] * along[2];
    // Every piece, rock or glow, is cut along both edges of the band, so that the
    // pieces either side of a line meet corner to corner where cracks cross.
    let cut = |piece: &Piece| {
      let above = clipped(piece, |at| off(at) - half_width);
      let below = clipped(piece, |at| -half_width - off(at));
      let within = clipped(&clipped(piece, |at| off(at) + half_width), |at| {
        half_width - off(at)
      });

      [above, below, within].map(|part| (part.len() >= 3).then_some(part))
    };
    let mut left = Vec::new();
    let mut glowing: Vec<Piece> = lit
      .iter()
      .flat_map(|piece| cut(piece).into_iter().flatten())
      .collect();

    for piece in &stone {
      let [above, below, within] = cut(piece);

      left.extend(above.into_iter().chain(below));
      glowing.extend(within);
    }

    lit = glowing;
    stone = left;
  }

  for (pieces, shape) in [(stone, rock), (lit, glow)] {
    for piece in pieces {
      let place = |at: &Weights| corners[0] * at[0] + corners[1] * at[1] + corners[2] * at[2];
      let points: Vec<u32> = piece.iter().map(|at| shape.point(place(at))).collect();

      if let [a, b, c] = points[..] {
        shape.triangle(a, b, c);

        continue;
      }

      // A piece of more corners may have three in a line along an edge it shares with
      // a neighbour, so it is fanned from its middle, never from a corner.
      let middle =
        piece.iter().fold(Vec3::ZERO, |sum, at| sum + place(at)) * (1.0 / real(piece.len().max(1)));
      let hub = shape.point(middle);

      for (at, &from) in points.iter().enumerate() {
        if let Some(&to) = points.get((at + 1) % points.len()) {
          shape.triangle(hub, from, to);
        }
      }
    }
  }
}

/// How near a line a corner counts as on it, in radians round the stone (about half a
/// millimetre on the ember rock): a line that passes nearer a corner than this would
/// cut off a piece too small to see (the mesh check's least triangle is a tenth of a
/// millimetre square).
const ON_THE_LINE: f64 = 1e-3;

/// The part of `piece` where `side` is not negative, or nothing where no corner of it
/// lies clear of the line. `side` must be even across the face (a sum of the weights),
/// so the part is a flat piece too.
fn clipped(piece: &[Weights], side: impl Fn(&Weights) -> f64) -> Piece {
  let side = |at: &Weights| {
    let value = side(at);

    if value.abs() < ON_THE_LINE {
      0.0
    } else {
      value
    }
  };
  let mut kept = Vec::new();

  if piece.iter().all(|at| side(at) <= 0.0) {
    return kept;
  }

  for (at, here) in piece.iter().enumerate() {
    let next = &piece[(at + 1) % piece.len()];
    let (now, then) = (side(here), side(next));

    if now >= 0.0 {
      kept.push(*here);
    }

    // A corner on the line is kept as it is, and not crossed at again.
    if (now > 0.0 && then < 0.0) || (now < 0.0 && then > 0.0) {
      let share = now / (now - then);

      kept.push([0, 1, 2].map(|corner| here[corner] + (next[corner] - here[corner]) * share));
    }
  }

  kept
}
