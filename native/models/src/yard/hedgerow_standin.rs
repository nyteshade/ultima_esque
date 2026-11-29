//! A hedge's far stand-in: a few large, flat billows where the finer level has many
//! small, round ones, painted and lit corner by corner from the rung before it, so that
//! it is lit as the hedge it replaces is from above and from the side alike.

use crate::landmark::kit::lean_normals;
use crate::math::Vec3;
use crate::model::Model;
use crate::number::{narrow, real};

/// How much a corner of a far stand-in counts toward the colour it is given, whatever
/// way it faces: a tenth, so that corners turned away still show between the others.
/// Same value as `SHOWS_FACING` in `prop/tree/broadleaf/build.rs`.
const SHOWS_FACING: f64 = 0.1;

/// How near a finer corner's way must be to a stand-in corner's way to be counted as
/// facing it: the cosine of forty-five degrees, a wider cone than the broadleaf's
/// horizon stand-in is painted over, because a hedge's stand-in is flatter than a
/// crown's and its corners stand for more of the crowd they replace.
const FACING_WITHIN: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// Repaints `coarse`, a hedge's far stand-in, corner by corner from `finer`, the rung
/// before it: each corner takes the mean colour of the finer corners that face its way,
/// weighed by how much of each faces that way, and the mean of their lighting normals.
/// A hedge's stand-in is a few large, flat billows where the finer level has many small
/// rounded ones, so its own faces are turned more squarely to the sky than the crowd
/// they stand for; painted and lit this way it is lit as the hedge it replaces is, from
/// above and from the side alike. The broadleaf's horizon stand-in is done the same way
/// in `prop/tree/broadleaf/build.rs`.
pub(super) fn painted_like_leaves(coarse: &mut Model, finer: &Model) {
  let mut leaves: Vec<(Vec3, [f64; 3])> = Vec::new();

  for mesh in [&finer.solid, &finer.sheets] {
    for vertex in &mesh.vertices {
      let [x, y, z] = vertex.normal.map(f64::from);

      leaves.push((
        Vec3::new(x, y, z).unit_or(Vec3::Y),
        vertex.color.map(f64::from),
      ));
    }
  }

  if leaves.is_empty() {
    return;
  }

  for mesh in [&mut coarse.solid, &mut coarse.sheets] {
    for vertex in &mut mesh.vertices {
      let [x, y, z] = vertex.normal.map(f64::from);
      let toward = Vec3::new(x, y, z).unit_or(Vec3::Y);
      let (mut sum, mut count) = (Vec3::ZERO, 0_usize);
      let (mut shown, mut weight) = ([0.0; 3], 0.0);

      for (way, color) in &leaves {
        if way.dot(toward) < FACING_WITHIN {
          continue;
        }

        let faces = way.dot(toward).max(0.0) + SHOWS_FACING;

        sum = sum + *way;
        count += 1;

        for (channel, total) in shown.iter_mut().enumerate() {
          *total += color[channel] * faces;
        }

        weight += faces;
      }

      // A corner of a hedgerow tree's crown stands for several of the finer corners,
      // whose ways differ: the more they differ, the less of their colour shows at once,
      // so the crown is darkened by how far their mean normal falls short of unit
      // length, as the broadleaf's horizon stand-in is. A billow of the hedge itself is
      // one long lump, whose corners all face much the same way, and is not darkened.
      let agree = if count > 0 && is_crown(sum * (1.0 / real(count)), toward) {
        (sum * (1.0 / real(count))).length()
      } else {
        1.0
      };

      if weight > 0.0 {
        vertex.color = shown.map(|channel| narrow(channel / weight * agree));
      }
    }
  }

  lean_like_leaves(coarse, finer);
}

/// Whether the mean of the finer corners a stand-in corner stands for, `mean`, is a
/// hedgerow tree's crown rather than the hedge's own: a crown is a rounded mass, lit from
/// its own middle, so its corners lean further up than the hedge's line would make them.
fn is_crown(mean: Vec3, toward: Vec3) -> bool {
  mean.unit_or(toward).y > toward.y + CROWN_ABOVE
}

/// How far below the ground a far stand-in's way out is measured from, in metres: a
/// stand-in is a few flat billows, and a flank corner of one must lean further up than a
/// flank corner of the crowd it replaces, so its way out is taken from under the hedge.
const BELOW: f64 = 0.6;

/// How much further up than the hedge's line a finer level's corners must lean for a
/// stand-in corner to be a hedgerow tree's crown rather than the hedge's own.
const CROWN_ABOVE: f64 = 0.1;

/// Leans the lighting normals of every corner of a hedge's far stand-in out of the plant
/// and upward, as a leaf's is leant: from the hedge's line under the ground for a billow
/// of the hedge, so that a flank faces away from the hedge and a little up, and from the
/// crown's own middle for a hedgerow tree's. A stand-in is a few flat billows where the
/// finer level has many round ones, so its flanks must lean further up than theirs to
/// stand for the crowd they replace. The corners keep their places, so only the way they
/// take the light changes.
fn lean_like_leaves(coarse: &mut Model, finer: &Model) {
  // The finer level's own normals, to find the way out of a hedgerow tree's crown: a
  // crown is a rounded mass lit from its own middle, and a billow of the hedge is a long
  // lump lit from the hedge's line.
  let mut leaves: Vec<Vec3> = Vec::new();

  for mesh in [&finer.solid, &finer.sheets] {
    for vertex in &mesh.vertices {
      let [x, y, z] = vertex.normal.map(f64::from);

      leaves.push(Vec3::new(x, y, z).unit_or(Vec3::Y));
    }
  }

  let outward = |at: Vec3, face: Vec3| {
    let from_line = Vec3::new(0.0, at.y + BELOW, at.z).unit_or(Vec3::Y);
    let mut sum = Vec3::ZERO;
    let mut count = 0_usize;

    for way in &leaves {
      if way.dot(face) < FACING_WITHIN {
        continue;
      }

      sum = sum + *way;
      count += 1;
    }

    if count == 0 {
      return from_line;
    }

    // A crown's corners are lit from its middle, which faces them up as well as out; a
    // hedge's from its line, which faces them out and only a little up. The finer
    // level's own corners say which this one stands for: where they lean further up
    // than the hedge's line would, they are a crown's.
    let mean = (sum * (1.0 / real(count))).unit_or(face);

    if mean.y > from_line.y + CROWN_ABOVE {
      mean
    } else {
      from_line
    }
  };

  for mesh in [&mut coarse.solid, &mut coarse.sheets] {
    lean_normals(mesh, 0, outward);
  }
}
