//! The stack of cones that stands for a conifer's whole crown on the horizon.

use std::f64::consts::{PI, TAU};

use rules::color::Rgb;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::number::real;
use crate::prop::tree::before_horizon::before_horizon;
use crate::prop::tree::timber::{cover, seen_colour};

use super::bough::Bough;
use super::kind::Conifer;
use super::needles::add_needles;
use super::needling::needling;
use super::snow::add_snow;

/// Sides and tiers of the stack of cones that stands for the whole crown on the
/// horizon.
const STAND_IN_CUT: (usize, usize) = (4, 5);

/// Sides of the stand-in: the first of [`STAND_IN_CUT`].
pub(super) const STAND_IN_SIDES: usize = STAND_IN_CUT.0;

/// How far the horizon's cone may be drawn in from the boughs' own reach, in the
/// level's smallest shown features: just under two, the most an outline may move
/// between levels unseen (`BOX_SHIFT_CELLS` in `tests/library/level_outline.rs`).
const STAND_IN_MOST_INSET: f64 = 1.9;

/// The least a tier of the horizon's stand-in narrows to before the next steps out, as
/// a share of that next tier's foot: a tenth, which is about a trunk in its needles.
const LEAST_NARROWED: f64 = 0.1;

/// The stand-in's outline as a profile to turn on a lathe of [`STAND_IN_SIDES`] sides,
/// and the two colours to paint it: its tiers' feet and their heads.
pub(super) fn stand_in(
  kind: &Conifer,
  boughs: &[Bough],
  detail: Detail,
  seed: u32,
) -> (Vec<(f64, f64)>, [Rgb; 2]) {
  // One cone stands for the crown: as tall, and as wide as it takes to cover what
  // the far level's boughs cover seen from the side.
  let far = before_horizon(detail.quality);
  let (needles, thinned) = needling(kind, far);
  let mut ragged = Mesh::new();

  add_needles(&mut ragged, &thinned, boughs, needles, seed);

  if kind.snow > 0.0 {
    add_snow(&mut ragged, kind, needles, boughs, far, seed);
  }

  let covered: Vec<[Vec3; 3]> = ragged.triangles().collect();
  let (sides, tiers) = STAND_IN_CUT;

  let cell = far.smallest_shown();
  let reach = covered.iter().flatten().fold(0.0_f64, |most, corner| {
    most.max(corner.x.abs()).max(corner.z.abs())
  });
  // Seen from above the far level covers a disc of this radius.
  let disc = (cover(&covered, cell, |point| (point.x, point.z)) / PI).sqrt();
  // Never drawn in by more than the level's own smallest shown feature, twice over.
  let least = (reach - STAND_IN_MOST_INSET * detail.smallest_shown()).max(0.0);
  // The stack is square in plan, a corner to each of the compass points, so that it
  // is as wide seen from the south as from the east: its corners stand out past the
  // disc by what gives it the disc's area.
  let turn = TAU / real(sides);
  let corners_out = (turn / turn.sin()).sqrt();
  let share = disc.clamp(least.min(reach), reach) * corners_out / kind.crown_radius;
  // The stand-in is a stack of tiers, each a cone frustum that narrows upward and
  // then steps out to the next, as the whorls themselves do. Its plan is the disc
  // above; how far each tier narrows is what makes its side view cover what the far
  // level's does: that area is the tiers' height times the sum of each tier's foot
  // and head radii, which is solved for the share a head is of the foot above it.
  let tier = (kind.height - kind.crown_foot) / real(tiers);
  let foot_of = |at: usize| kind.reach(kind.crown_foot + tier * real(at)) * share;
  let feet: f64 = (0..tiers).map(foot_of).sum();
  let heads: f64 = (1..tiers).map(foot_of).sum();
  let side = cover(&covered, cell, |point| (point.x, point.y));
  let narrowed = ((side / tier - feet) / heads.max(f64::MIN_POSITIVE)).clamp(LEAST_NARROWED, 1.0);
  let mut stack = Vec::with_capacity(tiers * 2 + 1);

  for at in 0..tiers {
    let height = kind.crown_foot + tier * real(at);

    if at > 0 {
      stack.push((foot_of(at) * narrowed, height));
    }

    stack.push((foot_of(at), height));
  }

  stack.push((0.0, kind.height));

  // Seen from above, what shows of a conifer is the ends of its boughs (and on a
  // snowy one the snow lying on them); seen from the side, also the dim needles, the
  // shade between one whorl and the next and the snow's flanks. So the tiers' feet,
  // which are all that shows from above, are painted what the rung before shows from
  // above; and their heads, tucked under the tier above, what makes a tier's side,
  // which runs from foot to head, show on the mean what that rung shows from the side.
  let seen = ragged;

  let looked = |toward: Vec3| seen_colour(&seen, toward, cell);
  let above = looked(Vec3::Y);
  let (south, east) = (looked(Vec3::Z), looked(Vec3::X));
  // A tier's side runs from its foot's colour to its head's, and is wider at its
  // foot: seen from the side it shows its foot's colour over this share of it (a
  // trapezoid shaded evenly from one edge to the other shows the wide edge's colour
  // over (2 wide + narrow) / 3 (wide + narrow) of it). The heads are painted what
  // makes the side show what the rung before shows from the side.
  let rims: Vec<(f64, f64)> = (0..tiers)
    .map(|at| {
      let head = if at + 1 < tiers {
        foot_of(at + 1) * narrowed
      } else {
        0.0
      };

      (foot_of(at), head)
    })
    .collect();
  let foot_shows = rims
    .iter()
    .map(|&(foot, head)| (2.0 * foot + head) / 3.0)
    .sum::<f64>()
    / rims
      .iter()
      .map(|&(foot, head)| foot + head)
      .sum::<f64>()
      .max(f64::MIN_POSITIVE);
  let side = [0, 1, 2].map(|channel| (south[channel] + east[channel]) / 2.0 * FLANK_LIGHT);
  let heads = [0, 1, 2].map(|channel| {
    ((side[channel] - foot_shows * above[channel]) / (1.0 - foot_shows).max(f64::MIN_POSITIVE))
      .max(0.0)
  });
  // Where the side is so much darker than the top that no head could be dark enough,
  // the head is black and the foot is painted the harmonic mean of what the top and
  // the side ask of it, so that the two views are off by the same share.
  let feet = [0, 1, 2].map(|channel| {
    let (top, flank) = (
      above[channel],
      side[channel] / foot_shows.max(f64::MIN_POSITIVE),
    );

    if heads[channel] > 0.0 {
      top
    } else {
      2.0 * top * flank / (top + flank).max(f64::MIN_POSITIVE)
    }
  });
  let colours = [feet, heads];

  (stack, colours)
}

/// How brightly the side of the stand-in is painted beside the colour the rung before
/// it shows from the side: five sixths. The stand-in's tiers are lit as facing up,
/// as needle cards are, where what shows of a crown from the side is needles in one
/// another's shade and the dark core of old shoots between the whorls. Measured
/// against the rung before the horizon by `trees_keep_their_colour_from_level_to_level`:
/// unpainted for it, the stand-in's side was about a fifth too bright in each of the
/// three conifers (17%, 20% and 21%).
const FLANK_LIGHT: f64 = 0.83;
