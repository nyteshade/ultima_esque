//! Tests that a broadleaf's crown keeps its lobes at every level of detail: seen from
//! 100 to 300 metres a crown is the shape of its clumps of leaves, never a smooth egg.
//!
//! The outline is measured as the crown's outer reach along rays from the middle of what
//! it covers, one every two degrees, as the picture shows it seen straight on from the
//! south, the east and above (from the north and the west the outline is the same, seen
//! from behind). Seen from a side, the rays within [`TRUNK_DEGREES`] of straight down are
//! left out: there the outline is the trunk's, not the crown's.
//!
//! - Its roughness is how far the reach strays from itself smoothed over
//!   [`SMOOTH_DEGREES`] either way, on the mean, as a share of the mean reach. The
//!   smoothing keeps the crown's overall shape (a tall crown is an egg, and that is no
//!   roughness), so what is left is its lobes and notches.
//! - Its lobes are the rises of the reach, smoothed over [`LOBE_SMOOTH_DEGREES`] either
//!   way, that stand more than [`LOBE_RISE`] of the mean reach above the lowest point
//!   between each and the next.

use models::{Bounds, LodChain, Model, Vec3, named_lods};

use crate::look::Look;
use crate::silhouette::{Looking, Silhouette};
use crate::support::{real, whole};

/// Rays round the crown: one every two degrees.
const RAYS: usize = 180;

/// How far either way the reach is smoothed to find the crown's overall shape, in degrees.
const SMOOTH_DEGREES: f64 = 40.0;

/// How far either way the reach is smoothed before its lobes are counted, in degrees:
/// enough to take out the ragged edge of single leaves.
const LOBE_SMOOTH_DEGREES: f64 = 8.0;

/// How far a lobe must stand above the lowest point between it and the next, as a share
/// of the mean reach.
const LOBE_RISE: f64 = 0.02;

/// Seen from a side, the rays this many degrees either side of straight down meet the
/// trunk, not the crown.
const TRUNK_DEGREES: f64 = 40.0;

/// Cells across the model's largest measure the outline is drawn on.
const CELLS_ACROSS: f64 = 240.0;

/// The broadleaf trees.
const BROADLEAVES: [&str; 2] = ["prop/broadleaf_a", "prop/broadleaf_b"];

/// The roughness and the lobes of `model`'s outline seen `looking`, on cells `cell`
/// metres across within `within`.
fn outline(model: &Model, looking: Looking, cell: f64, within: &Bounds) -> (f64, usize) {
  let picture = Silhouette::of(model, looking, cell, within);
  let middle = picture.middle().expect("a crown covers something");
  let rays: Vec<Option<f64>> = (0..RAYS)
    .map(|ray| {
      let angle = std::f64::consts::TAU * real(ray) / real(RAYS);
      let down = (angle.to_degrees() - 270.0).abs();

      if looking != Looking::Above && down < TRUNK_DEGREES {
        None
      } else {
        picture.reach(middle, angle)
      }
    })
    .collect();
  // The mean of the reach over the rays within `over` either way of `ray` that count.
  let smoothed = |ray: usize, over: f64| {
    let half = whole((over / (360.0 / real(RAYS))).round()).min(RAYS / 2);
    let (mut sum, mut count) = (0.0, 0.0);

    for step in 0..=half * 2 {
      let at = (ray + RAYS - half + step) % RAYS;

      if let Some(reach) = rays[at] {
        sum += reach;
        count += 1.0;
      }
    }

    (count > 0.0).then(|| sum / count)
  };
  let counted: Vec<usize> = (0..RAYS).filter(|&ray| rays[ray].is_some()).collect();
  let mean = counted.iter().filter_map(|&ray| rays[ray]).sum::<f64>() / real(counted.len());
  let roughness = counted
    .iter()
    .filter_map(|&ray| Some((rays[ray]? - smoothed(ray, SMOOTH_DEGREES)?).abs()))
    .sum::<f64>()
    / real(counted.len())
    / mean;
  // The lobes: walking round the counted rays in order, each peak that stands LOBE_RISE
  // above the trough since the last peak counts, and so does the trough before the next.
  let lightly: Vec<f64> = counted
    .iter()
    .filter_map(|&ray| smoothed(ray, LOBE_SMOOTH_DEGREES))
    .collect();
  let rise = LOBE_RISE * mean;
  let (mut lobes, mut rising, mut low, mut high) = (0, true, f64::MAX, f64::MIN);

  for reach in lightly.iter().chain(lightly.iter()) {
    if rising {
      high = high.max(*reach);

      if high - reach > rise {
        lobes += 1;
        rising = false;
        low = *reach;
      }
    } else {
      low = low.min(*reach);

      if reach - low > rise {
        rising = true;
        high = *reach;
      }
    }
  }

  // Twice round, so that a lobe across where the walk began is counted once: half.
  (roughness, lobes / 2)
}

/// The roughness and lobes of every level of `name`, from each view, and its brightness
/// from each, as (level, view, roughness, lobes, brightness).
fn measured(name: &str) -> Vec<(usize, Looking, f64, usize, f64)> {
  let chain = named_lods(name, 1.0).expect("a catalog name builds");
  let within = (0..LodChain::RUNGS)
    .filter_map(|rung| chain.rung(rung).bounds())
    .reduce(|a, b| a.joined(&b))
    .expect("a tree has a size");
  let largest = (0..3)
    .map(|axis| within.max[axis] - within.min[axis])
    .fold(0.0, f64::max);
  let cell = largest / CELLS_ACROSS;
  let mut found = Vec::new();

  for rung in (0..LodChain::RUNGS).step_by(2) {
    let model = chain.rung(rung);

    for looking in Looking::ALL {
      let (roughness, lobes) = outline(model, looking, cell, &within);
      let toward = match looking {
        Looking::South => Vec3::Z,
        Looking::East => Vec3::X,
        Looking::Above => Vec3::Y,
      };
      let look = Look::of(model, toward, cell, &within);
      let brightness = look.color.iter().sum::<f64>() / 3.0;

      found.push((rung / 2, looking, roughness, lobes, brightness));
    }
  }

  found
}

/// The least share of the near crown's roughness the horizon's stand-in keeps, from each
/// view. The stand-in is one shell of a few hundred faces for some thousands of leaves,
/// so it cannot carry every notch; below this share it reads as a smooth egg, as it did
/// before it was fitted to the leaves.
const KEPT_ROUGHNESS: f64 = 0.6;

/// The fewest lobes the horizon's stand-in shows from each view.
const FEWEST_LOBES: usize = 2;

/// How far the horizon's stand-in may be lighter or darker than the near crown, as a
/// share of the near crown's brightness, from each view.
const BRIGHTNESS_SHARE: f64 = 0.15;

#[test]
fn a_broadleafs_horizon_stand_in_keeps_its_lobes_and_its_light() {
  let mut found = Vec::new();

  for name in BROADLEAVES {
    let all = measured(name);
    let horizon = all.iter().map(|measure| measure.0).max().unwrap_or(0);

    for looking in Looking::ALL {
      let of = |level: usize| {
        all
          .iter()
          .find(|measure| measure.0 == level && measure.1 == looking)
          .copied()
          .expect("every level is measured from every view")
      };
      let (near, far) = (of(0), of(horizon));

      if far.2 < KEPT_ROUGHNESS * near.2 {
        found.push(format!(
          "{name} from {looking:?}: roughness {:.3} at the horizon against {:.3} near",
          far.2, near.2
        ));
      }

      if far.3 < FEWEST_LOBES {
        found.push(format!(
          "{name} from {looking:?}: {} lobes at the horizon",
          far.3
        ));
      }

      if (far.4 / near.4 - 1.0).abs() > BRIGHTNESS_SHARE {
        found.push(format!(
          "{name} from {looking:?}: brightness {:.4} at the horizon against {:.4} near",
          far.4, near.4
        ));
      }
    }
  }

  assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
#[ignore = "prints the measures of every level; run by hand when tuning a stand-in"]
fn print_the_crowns_outlines() {
  for name in BROADLEAVES {
    for (level, looking, roughness, lobes, brightness) in measured(name) {
      println!(
        "{name} level {level} {looking:?}: roughness {roughness:.3}, {lobes} lobes, \
         brightness {brightness:.4}"
      );
    }
  }
}
