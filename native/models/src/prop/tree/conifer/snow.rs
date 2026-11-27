//! The snow lying on a conifer's boughs.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Mesh, Paint, Shading, Surface, Wind};
use crate::number::real;
use crate::prop::tree::palette::SNOW;
use crate::prop::tree::timber::full_ball;
use crate::shape::{lathe, lump};

use std::f64::consts::{FRAC_PI_3, PI};

use super::bough::{BARE_SHARE, Bough, NEEDLED, Needles};
use super::kind::Conifer;

/// Pads of snow along a bough up close; fewer, longer ones from farther off.
const SNOW_PADS: usize = 3;

/// How finely a pad of snow is cut up close: 80 triangles, a rounded cushion.
const SNOW_CUTS: u32 = 1;

/// Sides of a pad of snow drawn as a spindle, at the near level: from the middle
/// distance on, where pads are spindles, they are four-sided.
const SPINDLE_SIDES: usize = 8;

/// Where a spindle's prism ends and its cones begin, as a share of its half-length
/// from the middle: halfway, so that each cone is a quarter of the whole.
const SPINDLE_SHOULDER: f64 = 0.5;

/// The fewest sides a spindle of snow has: four, a flat top and two level flanks. What
/// shows of a cushion is its top from above and its flank from the side, both lit as
/// the cushion's are; three sides would leave a corner up or down and a flank turned
/// to the ground, half as bright.
const SPINDLE_FEWEST: usize = 4;

/// How far a spindle's girth stands out beside the half-width and half-depth of the
/// cushion it stands for. The spindle is a prism with a pointed cone at each end, each
/// cone a quarter of its length: seen from above and from the side it is a hexagon,
/// three quarters of the box it fills, where a smooth cushion shows an ellipse, a
/// quarter of pi of it, so it stands out by pi over three.
const SPINDLE_GIRTH: f64 = FRAC_PI_3;

/// How lumpy a pad of snow is, as a share of its size: wind-packed, not moulded.
const SNOW_LUMPINESS: f64 = 0.25;

/// A bough shorter than this carries no pad of snow of its own, in metres: the whorls
/// at the very top hold only a dusting.
const LEAST_SNOWY_BOUGH: f64 = 0.35;

/// Adds the snow lying on every bough, whose needles are drawn as `needles`, as
/// closed pads.
pub(super) fn add_snow(
  mesh: &mut Mesh,
  kind: &Conifer,
  needles: Needles,
  boughs: &[Bough],
  detail: Detail,
  seed: u32,
) {
  let paint = Paint::new(SNOW, Surface::Plain).blown(Wind::Rising {
    foot: 0.0,
    top: kind.height,
  });
  let pads = detail.bands(SNOW_PADS);
  // While every twig is drawn a pad is a lumpy cushion lying among them. Where the
  // twigs become sprays (from 60 m) a pad a few pixels long is a spindle instead: a
  // pointed prism with as few sides as the rung allows, a fifth of the triangles. Pads and needles change together, at one rung, so that what shows of
  // the needles round the snow changes once.
  let cuts = detail.cuts(SNOW_CUTS);
  let rounded = needles == Needles::Twigs;
  let sides = detail.sides(SPINDLE_SIDES).max(SPINDLE_FEWEST);
  let spindle = lathe(
    &[
      (0.0, -1.0),
      (SPINDLE_GIRTH, -SPINDLE_SHOULDER),
      (SPINDLE_GIRTH, SPINDLE_SHOULDER),
      (0.0, 1.0),
    ],
    sides,
  );
  let stretch = square_extents(sides);

  for (at, bough) in boughs.iter().enumerate() {
    if bough.length < LEAST_SNOWY_BOUGH {
      continue;
    }

    for (pad, (share, half_width, half_length)) in
      snow_pads(bough, kind, pads).into_iter().enumerate()
    {
      let (middle, forward) = bough.at(kind, share);
      let aside = Vec3::Y.cross(forward).unit_or(Vec3::X);
      let up = forward.cross(aside);
      let origin = middle + up * (snow_rests(kind) + kind.snow / 2.0);

      if rounded {
        let own = seed.wrapping_add(u32::try_from(at * SNOW_PADS + pad).unwrap_or(0));
        let frame = Frame {
          x: aside * half_width,
          y: up * (kind.snow / 2.0),
          z: forward * half_length,
          origin,
        };

        mesh.add(
          &lump(full_ball(cuts), cuts, SNOW_LUMPINESS, own).placed(&frame),
          &paint,
          Shading::Round,
        );
      } else {
        // The spindle's axis runs along the bough, a flat of it uppermost.
        let (turn, (high, wide)) = (PI / real(sides), stretch);
        let (high, wide) = (up * (kind.snow / 2.0 * high), aside * (half_width * wide));
        let frame = Frame {
          x: high * turn.cos() + wide * turn.sin(),
          y: forward * half_length,
          z: wide * turn.cos() - high * turn.sin(),
          origin,
        };
        mesh.add(&spindle.clone().placed(&frame), &paint, Shading::Round);
      }
    }
  }
}

/// How much to stretch a turned shape of `sides` sides, turned half a side so that a
/// flat is uppermost, up and down and then across, for it to be as high and as wide as
/// the round shape it stands for: a three-sided one is a flat and a corner up and down,
/// one and a half radii, and two corners' width across, the root of three.
fn square_extents(sides: usize) -> (f64, f64) {
  let sides = sides.max(3);
  let corners = (0..sides).map(|corner| PI * (2.0 * real(corner) + 1.0) / real(sides));
  let extent = |part: &dyn Fn(f64) -> f64| {
    let (low, high) = corners
      .clone()
      .map(part)
      .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), at| {
        (low.min(at), high.max(at))
      });

    2.0 / (high - low).max(f64::MIN_POSITIVE)
  };

  (extent(&f64::cos), extent(&f64::sin))
}

/// Where snow lies on `bough`, as (share of the way along, half the snow's width
/// across the bough in metres, half its length in metres) for each of `pads` pads
/// from the bare part outward. Snow lies on the same share of the bough's width
/// however its needles are drawn. The pads run from where the needles begin to the
/// bough's tip, each overlapping the next by [`PAD_OVERLAP`] so that the snow lies
/// unbroken, and however many there are they cover the same length: a single pad is
/// as long as the needled part of the bough.
fn snow_pads(bough: &Bough, kind: &Conifer, pads: usize) -> Vec<(f64, f64, f64)> {
  let pads = pads.max(1);
  let needled = NEEDLED;
  // Half a pad's length, as a share of the bough's: the first pad's foot at the bare
  // part, the last's end at the tip, and each pad PAD_OVERLAP times the step between
  // two pads' middles.
  let half = needled / (2.0 * (1.0 + real(pads - 1) / PAD_OVERLAP));
  let step = if pads > 1 {
    (needled - 2.0 * half) / real(pads - 1)
  } else {
    0.0
  };

  (0..pads)
    .map(|pad| {
      let share = BARE_SHARE + half + step * real(pad);

      (
        share,
        bough.width(kind, share) * SNOW_WIDTH / 2.0,
        half * bough.length,
      )
    })
    .collect()
}

/// How far above a bough's line the top of its needles is, in metres: where snow
/// rests.
fn snow_rests(kind: &Conifer) -> f64 {
  kind.needle + SNOW_PROUD
}

/// How far snow on a bough stands above its needles' own surface before it is seen
/// from above rather than fighting them for the same depth, in metres.
const SNOW_PROUD: f64 = 0.03;

/// How much longer a pad of snow is than the step from one pad's middle to the next,
/// so that neighbouring pads run into each other and the snow lies unbroken.
const PAD_OVERLAP: f64 = 1.5;

/// The share of a bough's width that snow lies on: it slides off the outer third of
/// the branchlets, which bend under it.
const SNOW_WIDTH: f64 = 0.65;
