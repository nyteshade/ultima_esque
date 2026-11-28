//! Hair: locks that grow from a hairline and fall by the style, rather than a shell over
//! the skull.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::detail::Detail;
use crate::math::Vec3;
use crate::number::real;
use crate::shape::{Shape, Station, sweep};

use super::super::life_piece::LifePiece;
use super::head_measure::HeadMeasure;
use super::head_shape::surface_at;

/// The styles a person's hair may be cut in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HairStyle {
  /// A short crop, close to the head.
  Crop,
  /// Shoulder-length, loose.
  Loose,
  /// Long, tied back.
  Tied,
  /// A plait down the back.
  Plait,
  /// Receding, with a fringe left.
  Receding,
  /// A coif or kerchief over the hair, under any hat.
  Coif,
}

impl HairStyle {
  /// Every style, in the order of their numbers.
  pub const ALL: [Self; 6] = [
    Self::Crop,
    Self::Loose,
    Self::Tied,
    Self::Plait,
    Self::Receding,
    Self::Coif,
  ];

  /// The style a person's own number picks, `woman` choosing from the styles women wear.
  #[must_use]
  pub fn of(number: u64, woman: bool) -> Self {
    let styles: &[Self] = if woman {
      &[Self::Loose, Self::Tied, Self::Plait, Self::Coif, Self::Crop]
    } else {
      &[
        Self::Crop,
        Self::Crop,
        Self::Receding,
        Self::Tied,
        Self::Loose,
      ]
    };

    styles[usize::try_from(number % styles.len() as u64).unwrap_or(0)]
  }

  /// How far down the back of the head the hairline runs, as a share of the half height
  /// below the middle: a crop keeps it high, a long style lets it fall to the nape.
  fn nape(self) -> f64 {
    match self {
      Self::Crop | Self::Receding => -0.35,
      Self::Coif => -0.5,
      Self::Loose | Self::Tied | Self::Plait => -0.72,
    }
  }

  /// How far above the middle of the head the hairline sits, as a share of the half
  /// height: a receding hairline has climbed, the others sit where a grown head's does.
  fn hairline(self) -> f64 {
    match self {
      Self::Receding => 0.62,
      _ => 0.42,
    }
  }

  /// How far the hair falls below the head, in metres: to the shoulder for the long
  /// styles, and not at all for a crop.
  fn fall(self) -> f64 {
    match self {
      Self::Crop | Self::Receding => 0.0,
      Self::Coif => 0.06,
      Self::Loose => 0.24,
      Self::Tied => 0.16,
      Self::Plait => 0.30,
    }
  }

  /// The piece a style is shown as: a person has the one their number picks.
  #[must_use]
  pub fn piece(self) -> LifePiece {
    match self {
      Self::Crop => LifePiece::HairCrop,
      Self::Loose => LifePiece::LongHair,
      Self::Tied => LifePiece::HairTied,
      Self::Plait => LifePiece::HairPlait,
      Self::Receding => LifePiece::HairReceding,
      Self::Coif => LifePiece::Coif,
    }
  }

  /// How far a lock's end swings out from the head for each metre it falls: a plait is
  /// gathered in, a loose style spreads.
  fn swing(self) -> f64 {
    match self {
      Self::Plait | Self::Tied => 0.04,
      Self::Coif => 0.02,
      _ => 0.16,
    }
  }
}

/// How many locks grow round the head up close.
const NEAR_LOCKS: usize = 22;

/// How many locks a coif is made of: a cloth, so fewer and broader.
const COIF_LOCKS: usize = 14;

/// How thick a lock is, in metres, across the head: thin enough that the locks read as
/// separate strands.
const LOCK_THICKNESS: f64 = 0.010;

/// How far a lock stands off the skull, in metres: a few millimetres, so it lies on the
/// head rather than in it.
const LOCK_LIFT: f64 = 0.024;

/// How many stops a lock is swept through from the hairline to its end, up close.
const LOCK_STOPS: usize = 7;

/// How much a lock's thickness tapers from its root to its tip, as a share.
const LOCK_TAPER: f64 = 0.5;

/// The hair of one head, in the style the person's number picks.
#[must_use]
pub(super) fn hair(measure: &HeadMeasure, style: HairStyle, detail: &Detail) -> Shape {
  let locks = if style == HairStyle::Coif {
    detail.sides(COIF_LOCKS)
  } else {
    detail.sides(NEAR_LOCKS)
  };
  let fall = style.fall();
  let swing = style.swing();
  let stops = detail.bands(LOCK_STOPS).max(2);
  let mut shape = Shape::new();

  for lock in 0..locks {
    // Round from the face: the locks start at the hairline and run back over the crown.
    let azimuth = TAU * real(lock) / real(locks);
    let mut path: Vec<Station> = Vec::with_capacity(stops);

    for stop in 0..stops {
      let share = real(stop) / real(stops - 1);
      // Over the crown first, then down the back to the nape, and on past it by the
      // style's fall.
      let (round, up) = over_the_crown(style, azimuth, share);
      let over = surface_at(measure, round, up);
      let below = (share - 1.0).max(0.0) * fall;
      let away = Vec3::new(over.x, 0.0, over.z).unit_or(Vec3::Z);
      let at = Vec3::new(
        over.x + away.x * swing * below,
        over.y - below,
        over.z + away.z * swing * below,
      );
      // Stand the lock off the skull, out from the head's middle, so it lies on the head
      // rather than in it.
      let lift = (at - measure.centre).unit_or(Vec3::Y) * LOCK_LIFT;

      path.push(Station {
        at: at + lift,
        scale: 1.0 - LOCK_TAPER * share,
      });
    }

    shape.merge(&sweep(&lock_outline(LOCK_THICKNESS), &path, Vec3::Y, false));
  }

  shape
}

/// Where a lock is at `share` of the way from the hairline to its end: how far round the
/// head it has gone from the face, and how far up the head it is. A lock climbs from the
/// hairline over the crown, where every lock meets, and then falls down the back.
fn over_the_crown(style: HairStyle, own: f64, share: f64) -> (f64, f64) {
  let hairline = style.hairline();
  let nape = style.nape();

  if share <= HALF {
    // Up the forehead and over the crown, swinging round toward the back of the head.
    let climb = (share / HALF * FRAC_PI_2).sin();
    let round = own + (PI - own) * (share / HALF).powf(ROUND_TURN);

    (round, hairline + (1.0 - hairline) * climb)
  } else {
    // Down the back of the head to the nape.
    let down = (share - HALF) / HALF;

    (PI, 1.0 - (1.0 - nape) * down.powf(NAPE_FALL))
  }
}

/// Half of a whole.
const HALF: f64 = 0.5;

/// How a lock turns from its own place on the head round to the back as it climbs: a
/// power over one keeps it where it grew until it is near the crown.
const ROUND_TURN: f64 = 1.6;

/// How a lock falls down the back of the head: a power under one lets it drop quickly
/// from the crown and then lie along the skull.
const NAPE_FALL: f64 = 0.8;

/// The outline of one lock, as a flat strip `thickness` metres across.
fn lock_outline(thickness: f64) -> Vec<(f64, f64)> {
  let half = thickness / 2.0;

  vec![(-half, -half), (half, -half), (half, half), (-half, half)]
}
