//! A tuft of grass: many narrow blades from one root, with seed heads over them.

use rules::color::srgb_to_linear;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::Model;
use crate::prop::Prop;

use super::arc::Arc;
use super::blade::{blade, lance};
use super::dice::Dice;
use super::mix::mean;
use super::parts::Parts;
use super::thinning::Thinning;
use super::tuft_look::TuftLook;

/// How many steps a blade is cut into along its length up close: three lets it arch.
const BLADE_STEPS: usize = 3;

/// How many steps a seed head is cut into at every level: three puts a station where
/// it is widest, a third of the way along.
const HEAD_STEPS: usize = 3;

/// How far the midrib of a blade sits below its edges, as a share of its width: a
/// shallow V, the crease that lets a grass leaf stand.
const FOLD_SHARE: f64 = 0.3;

/// How much more a creased blade covers than a flat one of its width, seen from all
/// round: flat, it shows its width times the cosine of the angle it is seen at, 1 on
/// average over a quarter turn in units of 2/π; creased by [`FOLD_SHARE`], it shows
/// the larger of that and half its width times the cosine plus the crease's depth
/// times the sine, which overtakes past 59° and brings the average to 1.083.
const CREASE_COVER: f64 = 1.083;

/// The shortest blade, as a share of the longest: a tuft's young leaves are half the
/// length of its old ones, which is what makes its outline ragged.
const SHORTEST_SHARE: f64 = 0.45;

/// The least a blade leans, as a share of the tuft's most: the middle ones stand.
const LEAST_LEAN_SHARE: f64 = 0.1;

/// The shortest flowering stem, as a share of the tuft's height.
const SHORTEST_CULM: f64 = 0.7;

/// The most a flowering stem leans, as a share of the most a blade does: a stem is
/// stiff and stands nearly upright among the leaves.
const CULM_LEAN_SHARE: f64 = 0.35;

/// Width of a flowering stem at its foot, as a share of a blade's.
const CULM_WIDTH_SHARE: f64 = 0.6;

/// The widest a seed head is drawn, as a share of its length.
const HEAD_WIDEST: f64 = 0.5;

/// How far a seed head nods over along its length, in radians.
const HEAD_NOD: f64 = 0.5;

/// How much one tuft's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// How much one blade's brightness differs from another's, as a share either way.
const TONE_SPREAD: f64 = 0.12;

/// Sets a tuft's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 101;

/// A tuft of grass: creased blades of mixed length rooted close together, leaning out
/// and arching over, and flowering stems with a seed head each standing above them.
pub(super) fn tuft(look: &TuftLook, prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = look.size.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let tuft = Tuft {
    look,
    thinning: Thinning::of(detail, BLADE_STEPS, false),
    height,
    scale: height / look.size.reference_height,
  };
  let (blades, culms) = (
    tuft.thinning.grown(look.blades),
    tuft.thinning.grown(look.culms),
  );
  // Every member is grown once to find how far it reaches, and those the level keeps
  // are then grown again from the same draws, at the width they are drawn at.
  let mut draws = Vec::with_capacity(blades + culms);
  let mut reaches = Vec::with_capacity(blades + culms);

  for at in 0..blades + culms {
    let mut alone = Parts::new();

    draws.push(dice.clone());
    tuft.member(&mut alone, &mut dice, at, blades, 1.0);
    reaches.push(alone.reach());
  }

  for (at, (widen, mut draw)) in tuft
    .thinning
    .chosen(&reaches)
    .into_iter()
    .zip(draws)
    .enumerate()
  {
    if let Some(widen) = widen {
      tuft.member(&mut parts, &mut draw, at, blades, widen);
    }
  }

  parts.grown_to(height)
}

/// One tuft being grown: what its members share.
struct Tuft<'a> {
  /// The kind of grass.
  look: &'a TuftLook,
  /// How the tuft is thinned at this level.
  thinning: Thinning,
  /// Height of this tuft, in metres.
  height: f64,
  /// How much larger this tuft is than the reference.
  scale: f64,
}

impl Tuft<'_> {
  /// Adds the member at place `at`, drawn `widen` times its width: one of the first
  /// `blades` is a leaf blade, the rest are flowering stems.
  fn member(&self, parts: &mut Parts, dice: &mut Dice, at: usize, blades: usize, widen: f64) {
    if at < blades {
      self.blade(parts, dice, at, widen);
    } else {
      self.culm(parts, dice, at == blades, widen);
    }
  }

  /// Adds one leaf blade.
  fn blade(&self, parts: &mut Parts, dice: &mut Dice, at: usize, widen: f64) {
    let look = self.look;
    let out = Vec3::Z.turned_y(dice.angle());
    // A blade that roots near the rim leans out more than one in the middle.
    let rim = dice.unit().sqrt();
    let lean = look.lean * (LEAST_LEAN_SHARE + (1.0 - LEAST_LEAN_SHARE) * rim * dice.unit().sqrt());
    let arc = Arc {
      root: out * (look.foot * self.scale * rim),
      out,
      length: self.height * look.blade_share * dice.between(SHORTEST_SHARE, 1.0),
      lean,
      bend: lean * look.droop,
    };
    let tone = dice.between(1.0 - TONE_SPREAD, 1.0 + TONE_SPREAD);
    let width = look.blade_width * self.scale * widen;
    // From far off a blade is flat, and wider by what its crease showed from the side.
    let (broad, fold) = if self.thinning.creased {
      (width, width * FOLD_SHARE)
    } else {
      (width * CREASE_COVER, 0.0)
    };
    // A blade standing for several takes the mean of the kind's colours.
    let color = if widen > 1.0 {
      mean(look.colors)
    } else {
      look
        .colors
        .get(at % look.colors.len().max(1))
        .map_or(mean(look.colors), |color| srgb_to_linear(*color))
    };

    parts.sheet(
      blade(&self.thinning.stations(&arc), broad, fold),
      Paint::linear(color, Surface::Leaf).toned(tone),
      true,
    );
  }

  /// Adds one flowering stem with its seed head. The `first` is the tallest, so every
  /// tuft reaches its height.
  fn culm(&self, parts: &mut Parts, dice: &mut Dice, first: bool, widen: f64) {
    let look = self.look;
    let paint = Paint::new(look.head, Surface::Leaf);
    let out = Vec3::Z.turned_y(dice.angle());
    let lean = look.lean * CULM_LEAN_SHARE * dice.unit();
    let tall = dice.between(SHORTEST_CULM, 1.0);
    let head_length = look.head_length * self.scale;
    let stem = Arc {
      root: out * (look.foot * self.scale * dice.unit()),
      out,
      length: (self.height * if first { 1.0 } else { tall } - head_length).max(head_length),
      lean,
      bend: lean,
    };
    let stations = self.thinning.stations(&stem);
    let Some(top) = stations.last().copied() else {
      return;
    };
    let head = Arc {
      root: top.at,
      out,
      length: head_length,
      lean: lean * 2.0,
      bend: HEAD_NOD,
    };

    parts.sheet(
      blade(
        &stations,
        look.blade_width * self.scale * widen * CULM_WIDTH_SHARE,
        0.0,
      ),
      paint,
      true,
    );

    // The same sheet twice, crossed, gives the head body from every side.
    for on_edge in [false, true] {
      parts.sheet(
        lance(
          &head.points(HEAD_STEPS),
          // A head standing for several is wider, but never a kite: no wider than half
          // its own length.
          (look.head_width * self.scale * widen).min(head_length * HEAD_WIDEST),
          on_edge,
        ),
        paint,
        true,
      );
    }
  }
}
