//! How a clump of blades or stalks is thinned out with distance.

use crate::detail::{Detail, Lod};
use crate::number::{nearest, real, whole};

use crate::math::Vec3;

use super::arc::{Arc, ArcPoint};

/// One blade in how many a low clump keeps on each of the seven rungs of detail (near,
/// the rung between near and middle, middle, and so on to the horizon). A blade a
/// centimetre wide is two thirds of a pixel at 30 m, where two drawn as one of twice the
/// width cover the same; each rung twice as far keeps about half as many, as far as the
/// outline rule lets it.
const LOW_EVERY: [usize; 7] = [1, 1, 2, 3, 4, 8, 16];

/// As [`LOW_EVERY`] for a stand over a metre high, still sixteen pixels of stalks at
/// 120 m: from far off it keeps one stalk in two where a low tuft keeps one blade in
/// four, since a few wide stalks hide more of each other than many thin ones do.
const TALL_EVERY: [usize; 7] = [1, 1, 2, 2, 2, 6, 16];

/// Which of the seven rungs of detail a build is for, 0 (near) to 6 (the horizon): the
/// level's own rung, or the one after it for a build coarser than its level.
pub(super) fn rung(detail: Detail) -> usize {
  detail.lod.rank() * 2 + usize::from(detail.coarser > 1.0)
}

/// How far a blade's straight pieces may stand off its true curve, as a share of the
/// smallest thing the level shows: half, so that no piece leaves the pixel it was in.
const SAG_SHARE: f64 = 0.5;

/// What the length of a circular arc times the angle it turns through is divided by to
/// give how far its middle stands off its chord, for a gentle arc: r(1 - cos(a/2)) is
/// near r × a² / 8, and r × a is the length.
const CHORD_SAG: f64 = 8.0;

/// How a clump of blades is built at one level of detail. Up close every blade is
/// there; farther off the blades that make the clump's outline stay and every few of the
/// others are drawn as one, that many times wider, so the clump covers what it did, and
/// each is cut into fewer steps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Thinning {
  /// One blade in this many is kept.
  every: usize,
  /// How generous the build is: 1 is the stock budget.
  quality: f64,
  /// How many steps a blade is cut into along its length up close.
  near_steps: usize,
  /// The smallest thing this level shows, in metres.
  cell: f64,
  /// True up close, where stems are jointed.
  pub(super) fine: bool,
  /// True up close and at the middle distance, where a blade's crease still adds to
  /// what it covers seen from the side.
  pub(super) creased: bool,
  /// True on the horizon, where a clump is a few pixels and only its top is held.
  speck: bool,
}

impl Thinning {
  /// The thinning at a level of detail for blades cut into `near_steps` up close.
  /// `tall` is for a stand over a metre high: see [`TALL_EVERY`].
  pub(super) fn of(detail: Detail, near_steps: usize, tall: bool) -> Self {
    Self {
      every: if tall { TALL_EVERY } else { LOW_EVERY }
        .get(rung(detail))
        .copied()
        .unwrap_or(1),
      quality: detail.quality,
      near_steps: detail.bands(near_steps),
      cell: detail.smallest_shown(),
      fine: detail.is_near(),
      creased: matches!(detail.lod, Lod::Near | Lod::Middle),
      speck: detail.lod == Lod::Horizon,
    }
  }

  /// How many steps to cut a blade along `arc` into. Up close and at the middle distance
  /// as many as the kind has: an arching blade is steep where it is wide and level where
  /// it is narrow, and straightening it changes what it covers seen from above by a
  /// tenth. Farther off the fewest that keep its straight pieces within [`SAG_SHARE`] of
  /// the smallest thing the level shows of its true curve. A curve `length` long that
  /// turns by `bend` stands `length × bend / 8` off its chord at the middle, and a
  /// quarter of that for each doubling of the pieces.
  pub(super) fn steps(&self, arc: &Arc) -> usize {
    if self.creased {
      return self.near_steps;
    }

    let sag = arc.length * arc.bend.abs() / CHORD_SAG;
    let needed = whole((sag / (self.cell * SAG_SHARE)).sqrt().ceil()).max(1);

    needed.min(self.near_steps)
  }

  /// The points a blade along `arc` is built through at this level: its root, its tip
  /// and as many of the points between as [`Thinning::steps`] asks, each one of the
  /// points it is built through up close, so a coarser blade is the finer one with
  /// stations left out and never a different curve.
  pub(super) fn stations(&self, arc: &Arc) -> Vec<ArcPoint> {
    let fine = arc.points(self.near_steps);
    let (steps, last) = (self.steps(arc), fine.len().saturating_sub(1));

    (0..=steps)
      .filter_map(|step| fine.get(nearest(real(last * step) / real(steps))).copied())
      .collect()
  }

  /// How many blades a clump of `stock` blades has before any are left out: the stock
  /// number scaled by the quality, the same at every level so that each level thins the
  /// same clump.
  pub(super) fn grown(&self, stock: usize) -> usize {
    nearest(real(stock) * self.quality).max(1)
  }

  /// Which members of a clump are drawn at this level, given the box each fits in: see
  /// [`thinned`].
  pub(super) fn chosen(&self, reaches: &[Option<(Vec3, Vec3)>]) -> Vec<Option<f64>> {
    thinned(reaches, self.every, self.speck)
  }
}

/// Which members of a clump are drawn when one in `every` is kept, given the box each
/// fits in: for each, how many times wider than itself it is drawn, or `None` for one
/// left out.
///
/// The members that reach farthest east, west, north, south and up are the clump's
/// outline and are always drawn as they are, so the clump keeps its size and its ragged
/// edge at every level (with `only_top`, only the one that reaches highest). Of the
/// rest, the mass inside that outline, one in `every` is drawn, wider by as many as it
/// stands for.
pub(super) fn thinned(
  reaches: &[Option<(Vec3, Vec3)>],
  every: usize,
  only_top: bool,
) -> Vec<Option<f64>> {
  let farthest = |measure: &dyn Fn(&(Vec3, Vec3)) -> f64| {
    reaches
      .iter()
      .enumerate()
      .filter_map(|(at, reach)| Some((at, measure(reach.as_ref()?))))
      .max_by(|a, b| a.1.total_cmp(&b.1))
      .map(|(at, _)| at)
  };
  let top = farthest(&|reach| reach.1.y);
  let outline = if only_top {
    [top; 5]
  } else {
    [
      farthest(&|reach| reach.1.x),
      farthest(&|reach| -reach.0.x),
      farthest(&|reach| reach.1.z),
      farthest(&|reach| -reach.0.z),
      top,
    ]
  };
  let span = |at: &usize| {
    reaches
      .get(*at)
      .and_then(Option::as_ref)
      .map_or(0.0, |(low, high)| (*high - *low).length())
  };
  let mut inside: Vec<usize> = (0..reaches.len())
    .filter(|at| !outline.contains(&Some(*at)))
    .collect();

  // Taken evenly from the smallest to the largest, the kept ones stand fairly for
  // the ones left out: a chance run of long blades would swell the clump.
  inside.sort_by(|a, b| span(a).total_cmp(&span(b)));

  let kept = (inside.len() + every - 1 - every / 2) / every;
  let widen = real(inside.len()) / real(kept.max(1));
  let mut chosen: Vec<Option<f64>> = (0..reaches.len())
    .map(|at| outline.contains(&Some(at)).then_some(1.0))
    .collect();

  for at in inside.into_iter().skip(every / 2).step_by(every) {
    if let Some(slot) = chosen.get_mut(at) {
      *slot = Some(widen);
    }
  }

  chosen
}
