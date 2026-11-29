//! Painting a coarse stand-in with the colour of the finer model it replaces.

use crate::detail::{Detail, Lod, LodChain};
use crate::math::Vec3;
use crate::mesh::{Mesh, Surface};
use crate::model::Model;
use crate::number::narrow;

use super::seen::{Seen, Side, corners, vector};

/// Cells across each way of the pictures a stand-in is painted from. A stand-in is
/// drawn from 120 m and beyond, where a thing 3 m across covers 50 pixels; a hundred
/// cells each way is finer than any face of it is ever seen.
const CELLS_ACROSS: f64 = 96.0;

/// The least of a colour channel, linear, that a face's colour is scaled from: below
/// it a stand-in's face is as good as black and is painted the finer model's colour
/// outright instead.
const LEAST_CHANNEL: f64 = 1e-4;

/// Corners of a triangle.
const CORNERS: usize = 3;

/// The model `build` makes at `detail`. At the far rungs, where a thing is a stand-in
/// of a few faces, it is painted from the rung just finer than itself as that rung is
/// drawn (see [`painted_like`]): the far level from the rung after the middle level,
/// the rung after the far level from the far level, the horizon from the rung before
/// it. Each stand-in then keeps the colour of the very model it takes over from, which
/// is the pair a renderer shows one after the other, whatever its stand-in is made of.
pub(crate) fn built_alike(detail: Detail, build: impl Fn(Detail) -> Model) -> Model {
  painted_down(detail, &build)
}

/// The model `build` makes at `detail`, painted from the rung before it when that is a
/// far rung's stand-in, itself painted the same way.
fn painted_down(detail: Detail, build: &impl Fn(Detail) -> Model) -> Model {
  let model = build(detail);

  if matches!(detail.lod, Lod::Near | Lod::Middle) {
    return model;
  }

  painted_like(model, &painted_down(finer_rung(detail), build), detail)
}

/// How the rung just finer than `detail` is built: the level itself for the rung after
/// a level, the rung after the level before for a level. Every far rung's finer rung
/// lies nearer the middle level, so painting down from rung to rung ends there.
pub(crate) fn finer_rung(detail: Detail) -> Detail {
  let rung =
    (LodChain::rung_of(detail.lod) + usize::from(detail.coarser > 1.0)).min(LodChain::RUNGS - 1);

  LodChain::rung_detail(rung.saturating_sub(1), detail.quality)
}

/// `coarse` (built at `detail`) repainted so that, over every patch it can show (the
/// smallest thing worth drawing at its level), it shows the mean colour `finer` shows
/// there from the side each face is turned to: stones with their joints, leaves with
/// the earth between them, a basin with its water. Each face's colour is scaled by
/// how far the stand-in and the finer model part over the patches it is seen in, so a
/// stand-in of a few plain faces takes the finer model's colours outright, and one
/// built of the very parts the finer model has (fewer, larger billets in a stack) is
/// left as it is, its pale split faces and dark bark each keeping its own colour where
/// one mean over the two would light them alike.
///
/// Light is not part of it: a stand-in must itself be turned to the light as the faces
/// it stands for are. Shape, surfaces and everything else are left as they are; a glow
/// keeps its own colour, being its own light.
fn painted_like(mut coarse: Model, finer: &Model, detail: Detail) -> Model {
  let (Some(own), Some(other)) = (coarse.bounds(), finer.bounds()) else {
    return coarse;
  };
  let within = own.joined(&other);
  let largest = within.size().into_iter().fold(0.0, f64::max);

  if largest <= 0.0 {
    return coarse;
  }

  let seen = Side::ALL.map(|side| {
    (
      Seen::of(finer, side, &within, CELLS_ACROSS),
      Seen::of(&coarse, side, &within, CELLS_ACROSS),
    )
  });
  let patch = detail.smallest_shown();

  repaint(&mut coarse.solid, &seen, patch, false);
  repaint(&mut coarse.sheets, &seen, patch, true);

  for part in &mut coarse.moving {
    repaint(&mut part.mesh, &seen, patch, false);
    repaint(&mut part.sheets, &seen, patch, true);
  }

  coarse
}

/// Repaints one mesh from the six pictures `seen` of the finer model, each beside the
/// picture of the stand-in itself from the same side, matching them over patches
/// `patch` metres across. A face is matched from every side it is turned to, each by
/// the square of how far it is turned to it: the slope of a heap is seen from above and from the
/// side alike, and what shows of it from the side (the straw sticking out) counts. A
/// sheet (`two_sided`) is seen from both its faces, and matched from both.
fn repaint(mesh: &mut Mesh, seen: &[(Seen, Seen); 6], patch: f64, two_sided: bool) {
  let mut sums = vec![([0.0; CORNERS], 0.0); mesh.vertices.len()];

  for triangle in mesh.indices.as_chunks::<CORNERS>().0 {
    let Some(found) = corners(mesh, triangle) else {
      continue;
    };
    let points = found.map(|vertex| vector(vertex.position));
    let normal = (points[1] - points[0])
      .cross(points[2] - points[0])
      .unit_or(Vec3::ZERO);

    for (side, (finer, own)) in Side::ALL.iter().zip(seen) {
      let turned = if two_sided {
        normal.dot(side.toward_eye()).abs()
      } else {
        normal.dot(side.toward_eye())
      };

      if turned <= 0.0 {
        continue;
      }

      // As the share of the face's light that falls on it from that side: the
      // square of how far it is turned there, so that a face turned mostly up is
      // matched mostly from above.
      let weight = turned * turned;

      let cells = finer.shown_under(points, own);
      let Some((wanted, shown)) = finer.patch_means(own, &cells, finer.patch(patch)) else {
        continue;
      };

      for (&corner, vertex) in triangle.iter().zip(found) {
        let Some((sum, weights)) = usize::try_from(corner).ok().and_then(|at| sums.get_mut(at))
        else {
          continue;
        };

        for (((sum, has), wanted), shown) in sum.iter_mut().zip(vertex.color).zip(wanted).zip(shown)
        {
          *sum += weight
            * if shown > LEAST_CHANNEL {
              f64::from(has) * wanted / shown
            } else {
              wanted
            };
        }

        *weights += weight;
      }
    }
  }

  for (vertex, (sum, weights)) in mesh.vertices.iter_mut().zip(sums) {
    if weights <= 0.0 || vertex.surface == Surface::Glow {
      continue;
    }

    vertex.color = sum.map(|sum| narrow(sum / weights));
  }
}
