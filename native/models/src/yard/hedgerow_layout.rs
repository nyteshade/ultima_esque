//! Where the billows of a stretch of hedgerow stand: a low body along it, the uneven
//! top over it, let down where a gap has opened; and fewer, longer ones for far off.

use rules::hedge_runs::HEDGE_THICK;

use crate::math::Vec3;
use crate::number::{index, nearest, real, whole};

use crate::landmark::kit::Chance;

use super::billow::Billow;
use super::hedge_growth::HedgeGrowth;

/// How far apart the low billows of the hedge's body stand, in metres: one laid
/// pleacher's spread.
const BODY_SPACING: f64 = 0.9;

/// How far apart the billows of the hedge's top stand, in metres: half a shrub's
/// crown, so each overlaps the next by half.
const CROWN_SPACING: f64 = 0.42;

/// How far a billow's place along the hedge wanders from even spacing, in metres.
const WANDER: f64 = 0.15;

/// How tall the body is, as shares of the hedge's height: the least and the most.
const BODY_TOP: (f64, f64) = (0.8, 0.9);

/// How long a billow of the body reaches each way, as shares of the spacing: far
/// enough that each runs into the next.
const BODY_LONG: (f64, f64) = (0.85, 1.0);

/// How far a billow of the body reaches to either side, as shares of half the
/// hedge's thickness.
const BODY_THICK: (f64, f64) = (0.8, 1.0);

/// How far a billow reaches up and down from its middle, as a share of its top's
/// height: a body billow from the ground, a top billow a cap on the body.
const UP: (f64, f64) = (0.55, 0.42);

/// How far a billow of the top rises above or falls below the hedge's height, as a
/// share of it: a hedge cut by a flail every few years and grown out since.
const BILLOWING: f64 = 0.1;

/// The least and largest radius of a billow of the top, in metres, on a hedge
/// [`HEDGE_THICK`] (1.3 m) thick.
const CROWN_RADIUS: (f64, f64) = (0.32, 0.5);

/// How long a billow of the top is beside its radius: shrubs laid along the line grow
/// along it.
const CROWN_LONG: f64 = 1.2;

/// How thick a billow of the top is beside its radius, the least and the most, and
/// the most of the hedge's thickness it may take.
const CROWN_THICK: (f64, f64, f64) = (0.9, 1.25, 0.45);

/// How far a billow strays to either side of the hedge's line, as a share of its
/// thickness: the hedge is wider here and narrower there. The body strays half as far.
const STRAY: f64 = 0.16;

/// How far from each end of a stretch its top eases to the height every stretch shares
/// there, in metres, so neighbouring stretches of different heights meet.
const EASE: f64 = 1.2;

/// How far a stretch's end billows run past its end, as a share of their reach: into
/// the next stretch, so no light shows between them.
const OVERRUN: f64 = 0.35;

/// Half the width of a gap, in metres: where the hedge has thinned to stems, browsed
/// or broken by a beast pushing through.
pub(super) const GAP_HALF: f64 = 0.8;

/// How high what grows in a gap reaches, in metres, and how far a billow there
/// reaches along the hedge: tufts among the stems.
const GAP_TUFT: (f64, f64) = (0.5, 0.3);

/// How far the billows a far level sums the hedge into reach along it, as a share of
/// the spacing between them: each overlaps its neighbours, as the hedge is one mass.
const SUMMED_LONG: f64 = 0.85;

/// How far a summed billow's top sits from the mean of the tops it stands for toward the
/// highest of them, as a share: a little over halfway, so that it neither covers the gaps
/// they leave nor falls short of the hedge's own outline.
const SUMMED_TOP: f64 = 0.55;

/// How far a summed billow reaches up from its middle, as a share of its top: a little
/// more than a billow of the hedge itself, so that the stand-in's top is as broad and as
/// bright seen from above as the crowd of billows it stands for.
const SUMMED_UP: f64 = 0.55;

/// How much thicker a summed billow is than the billows it stands for reach: an
/// ellipse's cross-section is under four fifths of the box round it, and the crowd of
/// billows up close fills more of theirs.
const SUMMED_FULL: f64 = 1.04;

/// Seed of the summed billows' lumps. Any fixed number serves.
const SUMMED_SEED: u32 = 0x7375_6d64;

/// The billows of a stretch `width` long, `depth` thick and `height` high: a low body
/// along it and the billowing top over it, let down to tufts in a gap `gap` metres
/// along where there is one.
pub(super) fn hedge_billows(
  (width, depth, height): (f64, f64, f64),
  gap: Option<f64>,
  shrubs: usize,
  chance: &mut Chance,
) -> Vec<Billow> {
  // Every stretch is this high at its ends, where it meets the next: the middle of the
  // rule's range, so that stretches of different heights still meet, but never above the
  // stretch's own height, which would make a low hedge stand taller than the rule says.
  let joint = HedgeGrowth::height_of(HedgeGrowth::steps_at(0.5)).min(height);
  let eased = |x: f64, top: f64| {
    let share = ((width / 2.0 - x.abs()) / EASE).clamp(0.0, 1.0);

    joint + (top - joint) * share
  };
  // How far a billow at `x` is from the gap's edge: negative inside it.
  let from_gap = |x: f64| gap.map_or(f64::INFINITY, |place| (x - place).abs() - GAP_HALF);
  let thick = depth / HEDGE_THICK;
  let mut billows = Vec::new();

  for (spacing, crown) in [(BODY_SPACING, false), (CROWN_SPACING, true)] {
    let count = whole((width / spacing).ceil()).max(1);
    let step = width / real(count);

    for at in 0..count {
      let mut x = -width / 2.0 + step * (real(at) + 0.5) + chance.about(WANDER);
      let shrub = chance.below(shrubs);
      let seed = chance.seed();
      let stray = chance.about(depth * STRAY);
      let (along, top, across) = if crown {
        let radius = chance.between(CROWN_RADIUS.0, CROWN_RADIUS.1) * thick;

        (
          radius * CROWN_LONG,
          eased(x, height * chance.tone(BILLOWING)),
          (radius * chance.between(CROWN_THICK.0, CROWN_THICK.1)).min(depth * CROWN_THICK.2),
        )
      } else {
        (
          step * chance.between(BODY_LONG.0, BODY_LONG.1),
          height * chance.between(BODY_TOP.0, BODY_TOP.1),
          depth / 2.0 * chance.between(BODY_THICK.0, BODY_THICK.1),
        )
      };
      // A gap: the top is gone over it and the body stops at its edge, but for tufts.
      let (along, top) = match (crown, from_gap(x)) {
        (true, edge) if edge < along => continue,
        (false, edge) if edge < 0.0 => (GAP_TUFT.1, GAP_TUFT.0),
        (false, edge) => (along.min(edge.max(GAP_TUFT.1)), top),
        (true, _) => (along, top),
      };

      // The billows at the ends run on a little into the next stretch.
      if at == 0 {
        x -= along * OVERRUN;
      } else if at + 1 == count {
        x += along * OVERRUN;
      }

      let up = top * if crown { UP.1 } else { UP.0 };

      billows.push(Billow {
        middle: Vec3::new(x, top - up, if crown { stray } else { stray / 2.0 }),
        reach: Vec3::new(along, up, across),
        shrub,
        seed,
        // The hedge's line at the billow's own height: a flank corner faces away from
        // the line, level, and a corner over the top faces up.
        core: Vec3::new(x, top - up, 0.0),
        along: Vec3::X,
      });
    }
  }

  billows
}

/// The hedge's billows summed into fewer, `spacing` metres apart, for a far level:
/// each as long as its span, reaching the highest top and the farthest sides within
/// it, the first and the last as far as the billows they stand for. A hedge seen across a field is its outline, and its outline is its top.
pub(super) fn summed_billows(billows: &[Billow], depth: f64, spacing: f64) -> Vec<Billow> {
  summed_billows_up(billows, depth, spacing, SUMMED_UP, SUMMED_LONG)
}

/// The hedge's billows summed as [`summed_billows`] does, each reaching `up_share` times
/// its top above its middle and `long_share` times its span along the hedge: a flatter,
/// shorter billow for a level that shows only the hedge's outline.
pub(super) fn summed_billows_up(
  billows: &[Billow],
  depth: f64,
  spacing: f64,
  up_share: f64,
  long_share: f64,
) -> Vec<Billow> {
  // The summed billows reach exactly as far each way as the billows they stand for.
  let west = billows
    .iter()
    .map(|billow| billow.middle.x - billow.reach.x)
    .fold(f64::INFINITY, f64::min);
  let east = billows
    .iter()
    .map(|billow| billow.middle.x + billow.reach.x)
    .fold(f64::NEG_INFINITY, f64::max);
  let span = (east - west).max(spacing);
  let count = nearest(span / spacing).max(2);
  let along = span / real(count) * long_share;
  let step = (span - along * 2.0) / real(count - 1);

  (0..count)
    .map(|at| {
      let x = west + along + step * real(at);
      let within = billows
        .iter()
        .filter(|billow| (billow.middle.x - x).abs() <= step / 2.0 + billow.reach.x / 2.0);
      // Between the highest top and the mean: one billow stands for several, and as
      // high as the highest it would cover what they leave open between them.
      let tops: Vec<f64> = within.clone().map(Billow::top).collect();
      let highest = tops.iter().copied().fold(GAP_TUFT.0, f64::max);
      let top = if tops.is_empty() {
        highest
      } else {
        let mean = tops.iter().sum::<f64>() / real(tops.len());

        mean + (highest - mean) * SUMMED_TOP
      };
      let north = within
        .clone()
        .map(|billow| billow.middle.z - billow.reach.z)
        .fold(f64::INFINITY, f64::min);
      let south = within
        .clone()
        .map(|billow| billow.middle.z + billow.reach.z)
        .fold(f64::NEG_INFINITY, f64::max);
      // A summed billow is lit as the billows it stands for are: from the hedge's line
      // at its own height for the hedge's own, and from the crown's own middle for a
      // hedgerow tree's, which has no line. The nearest billow it stands for says which.
      let (shrub, axis) = within
        .clone()
        .next()
        .map_or((0, Vec3::X), |billow| (billow.shrub, billow.along));
      let core = within
        .clone()
        .min_by(|one, other| {
          let apart = |billow: &Billow| (billow.middle.x - x).abs();

          apart(one).total_cmp(&apart(other))
        })
        .map_or(Vec3::new(x, top * (1.0 - up_share), 0.0), |billow| {
          if billow.along == Vec3::ZERO {
            billow.core
          } else {
            Vec3::new(x, top * (1.0 - up_share), 0.0)
          }
        });
      let (north, south) = if north < south {
        (north, south)
      } else {
        (-depth / 2.0, depth / 2.0)
      };
      let up = top * up_share;

      Billow {
        middle: Vec3::new(x, top - up, f64::midpoint(north, south)),
        reach: Vec3::new(along, up, (south - north) / 2.0 * SUMMED_FULL),
        shrub,
        seed: SUMMED_SEED + index(at),
        core,
        along: axis,
      }
    })
    .collect()
}
