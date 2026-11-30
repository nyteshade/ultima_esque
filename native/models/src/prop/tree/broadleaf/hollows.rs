//! The hollows of the one shell that stands for a crown on the horizon, shaded as the
//! gaps between a crown's clumps of leaves are.
//!
//! A crown seen from afar is clumps of leaves with darker gaps between them, where the
//! light reaches less far in. The shell that stands for it follows the clumps in its
//! outline but, shaded smoothly, read as a smooth egg beside the leafy crowns nearer the
//! eye. Each corner of the shell that lies in a hollow, nearer the crown's middle than the
//! corners round it, is darkened as the gap it stands for is: on the crown's sides and
//! underside, not its top, which is in full sun, where the gaps barely show.

use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::number::{narrow, real};

/// How far in from the corners round it a corner must lie to be wholly in a hollow, as a
/// share of the shell's mean reach from the crown's middle.
const HOLLOW_DEPTH: f64 = 0.06;

/// How much darker a corner wholly in a hollow is drawn: the shade between two clumps,
/// where the leaves seen are the inner ones, lit by what comes between the outer.
const HOLLOW_DARKER: f64 = 0.25;

/// Darkens the corners of `shell`, a crown's stand-in about `middle`, by how far each lies
/// in a hollow of it.
pub(super) fn shade_hollows(shell: &mut Mesh, middle: Vec3) {
  let ways: Vec<Vec3> = shell
    .vertices
    .iter()
    .map(|vertex| {
      let [x, y, z] = vertex.position.map(f64::from);

      Vec3::new(x, y, z) - middle
    })
    .collect();
  let reach: Vec<f64> = ways.iter().map(|way| way.length()).collect();
  let mut around = vec![(0.0, 0_usize); reach.len()];

  for triangle in shell.indices.as_chunks::<3>().0 {
    for (at, corner) in triangle.iter().enumerate() {
      for other in [triangle[(at + 1) % 3], triangle[(at + 2) % 3]] {
        let (sum, count) = &mut around[*corner as usize];

        *sum += reach[other as usize];
        *count += 1;
      }
    }
  }

  let mean = reach.iter().sum::<f64>() / real(reach.len().max(1));

  for (((vertex, own), (sum, count)), way) in shell
    .vertices
    .iter_mut()
    .zip(&reach)
    .zip(&around)
    .zip(&ways)
  {
    if *count == 0 {
      continue;
    }

    // Squared, so that the rim of the top, which the view from above takes in, keeps its
    // light too.
    let sideways = (1.0 - way.unit_or(Vec3::Y).y.max(0.0)).powi(2);
    let hollow = ((sum / real(*count) - own) / (HOLLOW_DEPTH * mean)).clamp(0.0, 1.0) * sideways;
    let shade = narrow(1.0 - HOLLOW_DARKER * hollow);

    vertex.color = vertex.color.map(|channel| channel * shade);
  }
}
