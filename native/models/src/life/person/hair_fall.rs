//! The hair that falls past the head: a loose curtain to the shoulders, a tail or a bun
//! at the nape, and the rope of a plait down the back. Each is a closed mass of its own,
//! so a hair is closed wherever hair is drawn.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::number::real;
use crate::shape::{Shape, Station, sweep};

use super::super::sculpt::egg;
use super::hair::HairStyle;
use super::head_measure::HeadMeasure;

/// How wide the curtain of a loose style is across, in metres: wider than the neck, which
/// the hair falls past.
const CURTAIN_WIDTH: f64 = 0.085;

/// How deep the curtain is front to back, in metres: a lock's thickness, gathered from
/// the whole back of the head.
const CURTAIN_DEPTH: f64 = 0.028;

/// How far behind the deepest part of the skull a fall of hair hangs, in metres: hair
/// falls behind the head, so none of it is ever laid against the hollow at the nape.
const BEHIND_THE_SKULL: f64 = 0.016;

/// How many steps a loose style's curtain falls in up close.
const CURTAIN_STOPS: usize = 4;

/// How far a loose style's curtain reaches down, in metres: from behind the head to the
/// shoulders, which sit about 13 cm below the chin.
const CURTAIN_FALL: f64 = 0.16;

/// How high up the back of the head a loose style's curtain hangs from, as a share of the
/// half height: the hair is one mass from the crown, and the curtain overlaps the shell
/// where the two meet.
const CURTAIN_HEIGHT: f64 = -0.5;

/// How far behind the head's own back the curtain hangs, in metres.
const CURTAIN_BEHIND: f64 = CURTAIN_DEPTH / 2.0;

/// The radius of the bun a tied style gathers its hair into, in metres.
const BUN_RADIUS: f64 = 0.030;

/// How far the tail below a tied style's knot hangs, in metres.
const TAIL_LENGTH: f64 = 0.10;

/// How high up the back of the head a tied style gathers its hair, as a share of the half
/// height: a hand's width below the crown of the skull.
const TIE_HEIGHT: f64 = -0.45;

/// How high up the back of the head a coif is tied, as a share of the half height.
const KNOT_HEIGHT: f64 = -0.5;

/// How many lobes a plait is braided from.
const PLAIT_LOBES: usize = 7;

/// How many lobes a plait keeps when it is built for a head far off: a rope still reads
/// as a rope, and each lobe is a coarse ball that costs few triangles.
const FAR_LOBES: usize = 4;

/// The radius of one lobe of a plait, in metres: a lock of hair across.
const LOBE_RADIUS: f64 = 0.021;

/// How far one lobe of a plait stands to the side of the rope's middle, in metres: the
/// lobes are laid left, right, left, so the rope reads as braided.
const LOBE_SWING: f64 = 0.008;

/// How far a plait hangs below the nape, in metres.
const PLAIT_FALL: f64 = 0.22;

/// The hair of `style` that falls past the skull, as a shape of its own. A crop, a
/// receding style or a head on the horizon has none.
#[must_use]
pub(super) fn falling_hair(measure: &HeadMeasure, style: HairStyle, detail: &Detail) -> Shape {
  match (style, detail.lod) {
    (_, Lod::Horizon) | (HairStyle::Crop | HairStyle::Receding, _) => Shape::new(),
    (HairStyle::Loose, _) => curtain(measure, style, detail),
    (HairStyle::Tied, _) => tail(measure, style, detail),
    (HairStyle::Plait, _) => plait(measure, style, detail),
    (HairStyle::Coif, _) => knot(measure, detail),
  }
}

/// Where a fall of hair hangs from: behind the deepest part of the skull, at `height` as
/// a share of the half height above the middle. Hair falls behind the head rather than
/// against the nape, where the skull turns in sharply toward the neck.
fn behind_the_head(measure: &HeadMeasure, height: f64) -> Vec3 {
  Vec3::new(
    0.0,
    measure.centre.y + measure.half_height * height,
    measure.centre.z - measure.half_depth - BEHIND_THE_SKULL,
  )
}

/// A loose style's curtain: a flat fall of hair from the nape to the shoulders, behind the
/// head and the ears.
fn curtain(measure: &HeadMeasure, _style: HairStyle, detail: &Detail) -> Shape {
  let top = behind_the_head(measure, CURTAIN_HEIGHT);
  let stops = detail.bands(CURTAIN_STOPS).max(2);
  let path: Vec<Station> = (0..stops)
    .map(|stop| {
      let share = real(stop) / real(stops - 1);

      let at = Vec3::new(
        top.x,
        top.y - CURTAIN_FALL * share,
        top.z - CURTAIN_BEHIND - CURTAIN_GIVE * share,
      );
      Station {
        at,
        // The fall gathers a little as it leaves the head.
        scale: 1.0 - CURTAIN_GATHER * share,
      }
    })
    .collect();

  sweep(&curtain_outline(), &path, Vec3::Z, false)
}

/// How far the bottom of a curtain swings out behind the head, in metres.
const CURTAIN_GIVE: f64 = 0.006;

/// How much a curtain draws in at its ends, as a share.
const CURTAIN_GATHER: f64 = 0.18;

/// The outline of a curtain, as a flattened ring: `side` across the back, `lift` front to
/// back, counter-clockwise.
fn curtain_outline() -> Vec<(f64, f64)> {
  let sides = 10;

  (0..sides)
    .map(|side| {
      let angle = TAU * real(side) / real(sides);

      (
        CURTAIN_WIDTH * angle.cos(),
        CURTAIN_DEPTH / 2.0 * angle.sin(),
      )
    })
    .collect()
}

/// A tied style's hair: a bun gathered at the nape, with a short tail hanging below it.
fn tail(measure: &HeadMeasure, _style: HairStyle, detail: &Detail) -> Shape {
  let at = behind_the_head(measure, TIE_HEIGHT) - Vec3::new(0.0, 0.0, BUN_RADIUS);
  let mut shape = egg(
    detail,
    at,
    Vec3::new(BUN_RADIUS, BUN_RADIUS * 0.85, BUN_RADIUS),
    TIE_CUTS,
  );
  let below = Vec3::new(0.0, TAIL_LENGTH, -BUN_RADIUS * 0.2);
  let stations = [
    Station { at, scale: 1.0 },
    Station {
      at: at - below,
      scale: 0.55,
    },
  ];
  let outline: Vec<(f64, f64)> = (0..TAIL_SIDES)
    .map(|side| {
      let angle = TAU * real(side) / real(TAIL_SIDES);

      (
        BUN_RADIUS * 0.55 * angle.cos(),
        BUN_RADIUS * 0.45 * angle.sin(),
      )
    })
    .collect();

  shape.merge(&sweep(&outline, &stations, Vec3::Z, false));
  shape
}

/// How finely the bun of a tied style is cut: three cuts give a ball of 1,280 triangles,
/// which the near rung cannot spare for a part under 3 cm across.
const TIE_CUTS: u32 = 2;

/// How many sides the tail below a tied style's knot has.
const TAIL_SIDES: usize = 6;

/// A plait: a rope of lobes down the back, each lobe laid to one side and then the other
/// so the rope reads as braided.
fn plait(measure: &HeadMeasure, _style: HairStyle, detail: &Detail) -> Shape {
  let nape = behind_the_head(measure, TIE_HEIGHT) - Vec3::new(0.0, 0.0, LOBE_RADIUS);
  let mut shape = Shape::new();

  let lobes = if detail.lod >= Lod::Far {
    FAR_LOBES
  } else {
    PLAIT_LOBES
  };

  for lobe in 0..lobes {
    let share = real(lobe) / real(lobes - 1);
    // Alternate the lobes across the rope's middle, and lean each one the way it lies.
    let across = if lobe % 2 == 0 {
      LOBE_SWING
    } else {
      -LOBE_SWING
    };
    let at = Vec3::new(
      nape.x + across,
      nape.y - LOBE_RADIUS * 0.6 - PLAIT_FALL * share,
      nape.z - LOBE_RADIUS * 0.9,
    );

    shape.merge(&egg(
      detail,
      at,
      Vec3::new(LOBE_RADIUS, LOBE_RADIUS * 1.25, LOBE_RADIUS * 0.9),
      LOBE_CUTS,
    ));
  }

  shape
}

/// How finely one lobe of a plait is cut: a coarse ball is enough for a lock 2 cm across,
/// and a plait has seven of them.
const LOBE_CUTS: u32 = 1;

/// The knot of a coif, tied at the nape: a small ball of cloth at the end of its hem.
fn knot(measure: &HeadMeasure, detail: &Detail) -> Shape {
  let nape = behind_the_head(measure, KNOT_HEIGHT) - Vec3::new(0.0, 0.0, KNOT_RADIUS);
  let at = nape;

  egg(
    detail,
    at,
    Vec3::new(KNOT_RADIUS, KNOT_RADIUS, KNOT_RADIUS),
    LOBE_CUTS,
  )
}

/// The radius of the knot of a coif, in metres: a thumb's width of cloth.
const KNOT_RADIUS: f64 = 0.020;
