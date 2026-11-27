//! The measures each four-footed animal is built to.

use super::super::species::Species;

/// What grows on an animal's head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Headgear {
  /// Nothing.
  Bare,
  /// Short horns curving out and up, as cattle have.
  Curved,
  /// Long ringed horns swept back, as antelope have.
  Ringed,
  /// A heavy boss across the brow with horns hooking down and up, as the musk ox has.
  Boss,
  /// A stag's branching antlers.
  Branching,
  /// Broad flat antlers with points round their edge, as the elk has.
  Palmate,
}

/// The measures of one kind of four-footed animal, in metres and radians, standing at
/// rest with its legs straight under it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Build {
  /// Height of the top of the shoulders.
  pub withers: f64,
  /// Length of the body from rump to breast.
  pub length: f64,
  /// Half the body's depth, back to belly, at its fullest.
  pub half_depth: f64,
  /// Half the body's width at its fullest.
  pub half_width: f64,
  /// How far each leg stands from the middle line.
  pub leg_out: f64,
  /// Length of the neck from the shoulders to the head.
  pub neck_length: f64,
  /// Radius of the neck where it leaves the shoulders.
  pub neck_radius: f64,
  /// How far the neck rises above level, carried at rest.
  pub neck_rise: f64,
  /// How far the middle of the neck sags below the straight line from shoulders to head:
  /// a camel's neck runs forward and down before it rises.
  pub neck_dip: f64,
  /// Length of the head from the poll to the muzzle.
  pub head_length: f64,
  /// Half the head's width at the cheeks.
  pub head_radius: f64,
  /// Half the muzzle's width.
  pub muzzle_radius: f64,
  /// How far the face points below level.
  pub head_droop: f64,
  /// Length and half-width of an ear.
  pub ear: (f64, f64),
  /// Length of the tail and its radius at the root; true for a tail that ends in a
  /// long tuft (a switch).
  pub tail: (f64, f64, bool),
  /// What grows on the head.
  pub headgear: Headgear,
  /// True for a camel's hump.
  pub hump: bool,
  /// True for a sheep's fleece: a woolly body and a dark face and legs.
  pub fleece: bool,
  /// True for a coat that hangs in a long skirt below the belly, as the musk ox's does.
  pub shaggy: bool,
  /// True for a mane along the top of the neck.
  pub mane: bool,
}

/// Cattle of an old breed: 1.3 m at the shoulder and 1.75 m long, smaller than a modern
/// cow, with a deep chest and a long tail with a switch.
const CATTLE: Build = Build {
  withers: 1.3,
  length: 1.75,
  half_depth: 0.36,
  half_width: 0.3,
  leg_out: 0.17,
  neck_length: 0.46,
  neck_radius: 0.25,
  neck_rise: 0.12,
  neck_dip: 0.0,
  head_length: 0.5,
  head_radius: 0.13,
  muzzle_radius: 0.09,
  head_droop: 0.95,
  ear: (0.15, 0.06),
  tail: (0.8, 0.035, true),
  headgear: Headgear::Curved,
  hump: false,
  fleece: false,
  shaggy: false,
  mane: false,
};

/// A hill sheep: 0.72 m at the shoulder, round in its fleece, with a short tail.
const SHEEP: Build = Build {
  withers: 0.72,
  length: 1.0,
  half_depth: 0.25,
  half_width: 0.24,
  leg_out: 0.1,
  neck_length: 0.28,
  neck_radius: 0.11,
  neck_rise: 0.45,
  neck_dip: 0.0,
  head_length: 0.27,
  head_radius: 0.065,
  muzzle_radius: 0.045,
  head_droop: 0.95,
  ear: (0.09, 0.035),
  tail: (0.18, 0.04, false),
  headgear: Headgear::Bare,
  hump: false,
  fleece: true,
  shaggy: false,
  mane: false,
};

/// A savanna antelope of the hartebeest's size: 1.05 m at the shoulder, light, long in
/// the leg, its neck carried high.
const ANTELOPE: Build = Build {
  withers: 1.05,
  length: 1.15,
  half_depth: 0.24,
  half_width: 0.17,
  leg_out: 0.1,
  neck_length: 0.48,
  neck_radius: 0.1,
  neck_rise: 0.9,
  neck_dip: 0.0,
  head_length: 0.32,
  head_radius: 0.065,
  muzzle_radius: 0.042,
  head_droop: 1.05,
  ear: (0.15, 0.045),
  tail: (0.3, 0.025, true),
  headgear: Headgear::Ringed,
  hump: false,
  fleece: false,
  shaggy: false,
  mane: false,
};

/// The musk ox: 1.3 m at the shoulder with its hump of hair, low-slung, the coat hanging
/// nearly to the ground, the head carried low.
const MUSK_OX: Build = Build {
  withers: 1.3,
  length: 1.6,
  half_depth: 0.4,
  half_width: 0.36,
  leg_out: 0.16,
  neck_length: 0.32,
  neck_radius: 0.26,
  neck_rise: 0.05,
  neck_dip: 0.0,
  head_length: 0.45,
  head_radius: 0.14,
  muzzle_radius: 0.1,
  head_droop: 1.15,
  ear: (0.06, 0.035),
  tail: (0.1, 0.04, false),
  headgear: Headgear::Boss,
  hump: false,
  fleece: false,
  shaggy: true,
  mane: false,
};

/// A red deer stag: 1.15 m at the shoulder, slender legs, the neck carried high.
const RED_DEER: Build = Build {
  withers: 1.15,
  length: 1.25,
  half_depth: 0.27,
  half_width: 0.2,
  leg_out: 0.11,
  neck_length: 0.6,
  neck_radius: 0.13,
  neck_rise: 0.85,
  neck_dip: 0.0,
  head_length: 0.38,
  head_radius: 0.075,
  muzzle_radius: 0.048,
  head_droop: 1.0,
  ear: (0.18, 0.055),
  tail: (0.13, 0.03, false),
  headgear: Headgear::Branching,
  hump: false,
  fleece: false,
  shaggy: false,
  mane: false,
};

/// An elk bull: 1.85 m at the high shoulders, long-legged, a long heavy face.
const ELK: Build = Build {
  withers: 1.85,
  length: 1.9,
  half_depth: 0.42,
  half_width: 0.31,
  leg_out: 0.19,
  neck_length: 0.55,
  neck_radius: 0.21,
  neck_rise: 0.3,
  neck_dip: 0.0,
  head_length: 0.66,
  head_radius: 0.12,
  muzzle_radius: 0.11,
  head_droop: 1.15,
  ear: (0.22, 0.07),
  tail: (0.1, 0.04, false),
  headgear: Headgear::Palmate,
  hump: false,
  fleece: false,
  shaggy: false,
  mane: false,
};

/// A one-humped camel: 1.85 m at the shoulder, its hump to 2.2 m, a long neck that runs
/// forward and then up, a small head carried nearly level.
const CAMEL: Build = Build {
  withers: 1.85,
  length: 1.55,
  half_depth: 0.34,
  half_width: 0.27,
  leg_out: 0.17,
  neck_length: 0.95,
  neck_radius: 0.14,
  neck_rise: 0.15,
  neck_dip: 0.28,
  head_length: 0.46,
  head_radius: 0.1,
  muzzle_radius: 0.08,
  head_droop: 0.3,
  ear: (0.07, 0.035),
  tail: (0.5, 0.03, true),
  headgear: Headgear::Bare,
  hump: true,
  fleece: false,
  shaggy: false,
  mane: false,
};

/// A pack mule: 1.45 m at the shoulder, long ears, a short upright mane and a tail with
/// a switch.
const MULE: Build = Build {
  withers: 1.45,
  length: 1.55,
  half_depth: 0.31,
  half_width: 0.24,
  leg_out: 0.14,
  neck_length: 0.7,
  neck_radius: 0.17,
  neck_rise: 0.7,
  neck_dip: 0.0,
  head_length: 0.58,
  head_radius: 0.1,
  muzzle_radius: 0.085,
  head_droop: 1.05,
  ear: (0.28, 0.065),
  tail: (0.75, 0.04, true),
  headgear: Headgear::Bare,
  hump: false,
  fleece: false,
  shaggy: false,
  mane: true,
};

impl Build {
  /// The measures of a species.
  pub(super) fn of(species: Species) -> Self {
    match species {
      Species::Cattle => CATTLE,
      Species::Sheep => SHEEP,
      Species::Antelope => ANTELOPE,
      Species::MuskOx => MUSK_OX,
      Species::RedDeer => RED_DEER,
      Species::Elk => ELK,
      Species::Camel => CAMEL,
      Species::Mule => MULE,
    }
  }

  /// Height of the body's middle line: below the withers by most of its depth, the top
  /// of the shoulders standing a little above the back.
  pub(super) fn body_height(&self) -> f64 {
    self.withers - self.half_depth * WITHERS_ABOVE_BACK
  }

  /// Height of the knee of the foreleg and of the hock of the hind leg: near half way up
  /// the leg, which is the body's middle line above the ground.
  pub(super) fn knee_height(&self) -> f64 {
    self.body_height() * KNEE_SHARE
  }

  /// Where the shoulder joint and the hip joint are along the body, forward of its middle
  /// and behind it.
  pub(super) fn leg_reach(&self) -> (f64, f64) {
    (self.length * FORE_REACH, -self.length * HIND_REACH)
  }
}

/// The withers stand this share of the body's half-depth above its middle line: the
/// spines of the shoulder blades rise just above the back.
const WITHERS_ABOVE_BACK: f64 = 0.92;

/// The knee and the hock are this share of the way up from the ground to the body's
/// middle line.
const KNEE_SHARE: f64 = 0.47;

/// The shoulder joint is this share of the body's length forward of its middle, and the
/// hip joint this share behind it.
const FORE_REACH: f64 = 0.3;
/// See [`FORE_REACH`].
const HIND_REACH: f64 = 0.32;
