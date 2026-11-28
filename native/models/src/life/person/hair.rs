//! Hair: locks that grow from a hairline and fall by the style, rather than a shell over
//! the skull. Far off, where a head is a few pixels, each style is one broad lock instead.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::detail::{Detail, Lod};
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

  /// The style's number: its place in [`HairStyle::ALL`]. A person's model is built once
  /// for each style, and this is the variant that shows it.
  #[must_use]
  pub fn number(self) -> u8 {
    let place = Self::ALL
      .iter()
      .position(|style| *style == self)
      .unwrap_or(0);

    // Six styles: the place fits a byte.
    u8::try_from(place).unwrap_or(0)
  }

  /// The style whose number is `variant`, and the first style for a number past the end.
  #[must_use]
  pub fn of_variant(variant: u8) -> Self {
    Self::ALL
      .get(usize::from(variant))
      .copied()
      .unwrap_or(Self::ALL[0])
  }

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

  /// The piece a style's hair is: the corners of the hair a person's model carries for
  /// this style. A hood or a helm takes it off the look, and the hair is then not drawn.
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

/// How many locks grow round the head up close. Eight, not the twenty-two a head of hair
/// would have, because a person's near rung has to stay inside its triangle budget; each
/// lock is made broad enough to cover its share of the head (see [`lock_thickness`]).
const NEAR_LOCKS: usize = 8;

/// How many locks a coif is made of: a cloth, so fewer and broader.
const COIF_LOCKS: usize = 7;

/// How much of the head's girth one lock covers, as a share: a little over one, so
/// neighbouring locks overlap and no scalp shows between them.
const LOCK_COVER: f64 = 1.15;

/// How far a lock's middle stands off the skull, in metres, over and above half its own
/// thickness: a few millimetres, so it lies on the head rather than in it. A lock is a
/// flat strip, and its edges are half its thickness either side of its middle, so the
/// middle has to stand off by at least that much for no edge to sink into the skull.
const LOCK_LIFT: f64 = 0.016;

/// How many stops a lock is swept through from the hairline to its end, up close.
const LOCK_STOPS: usize = 4;

/// How much a lock's thickness tapers from its root to its tip, as a share.
const LOCK_TAPER: f64 = 0.5;

/// How many stops the one broad lock of a far-off head is swept through: enough to arc
/// over the crown rather than cut through it.
const CAP_STOPS: usize = 2;

/// How much of the head's width the one broad lock of a far-off head covers, as a share.
const CAP_COVER: f64 = 1.1;

/// The hair of one head, in `style`.
#[must_use]
pub(super) fn hair(measure: &HeadMeasure, style: HairStyle, detail: &Detail) -> Shape {
  if detail.lod >= Lod::Far {
    return hair_cap(measure, style);
  }

  let near = if style == HairStyle::Coif {
    COIF_LOCKS
  } else {
    NEAR_LOCKS
  };
  let locks = detail.sides(near);
  let thickness = lock_thickness(measure, locks);
  let lift = LOCK_LIFT + thickness / 2.0;
  let stops = detail.bands(LOCK_STOPS).max(2);
  let mut shape = Shape::new();

  for lock in 0..locks {
    // Round from the face: the locks start at the hairline and run back over the crown.
    let azimuth = TAU * real(lock) / real(locks);
    let path: Vec<Station> = (0..stops)
      .map(|stop| {
        let share = real(stop) / real(stops - 1);

        Station {
          at: lock_at(measure, style, azimuth, share, lift),
          scale: 1.0 - LOCK_TAPER * share,
        }
      })
      .collect();

    shape.merge(&sweep(&lock_outline(thickness), &path, Vec3::Y, false));
  }

  shape
}

/// The hair of a head seen from far off, where it is a coloured cap a few pixels across:
/// one broad lock over the crown and down the back, in the style's own colour and piece.
fn hair_cap(measure: &HeadMeasure, style: HairStyle) -> Shape {
  let path: Vec<Station> = (0..CAP_STOPS)
    .map(|stop| {
      let share = real(stop) / real(CAP_STOPS - 1);

      Station {
        at: lock_at(measure, style, 0.0, share, LOCK_LIFT + CAP_THICKNESS / 2.0),
        scale: 1.0,
      }
    })
    .collect();

  sweep(&cap_outline(measure), &path, Vec3::Y, false)
}

/// How thick a lock is, in metres, so that `locks` of them cover the head's girth.
fn lock_thickness(measure: &HeadMeasure, locks: usize) -> f64 {
  TAU * measure.half_width / real(locks.max(1)) * LOCK_COVER
}

/// Where a lock is at `share` of the way from the hairline to its end, stood off the
/// skull so that it lies on the head rather than in it.
fn lock_at(measure: &HeadMeasure, style: HairStyle, azimuth: f64, share: f64, lift: f64) -> Vec3 {
  // Over the crown first, then down the back to the nape, and on past it by the style's
  // fall.
  let (round, up) = over_the_crown(style, azimuth, share);
  let over = surface_at(measure, round, up);
  let below = (share - 1.0).max(0.0) * style.fall();
  let away = Vec3::new(over.x, 0.0, over.z).unit_or(Vec3::Z);
  let at = Vec3::new(
    over.x + away.x * style.swing() * below,
    over.y - below,
    over.z + away.z * style.swing() * below,
  );

  at + (at - measure.centre).unit_or(Vec3::Y) * lift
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

/// The outline of the one broad lock of a far-off head: a flat triangle as wide as the
/// head, which is the cheapest closed outline a sweep can carry.
fn cap_outline(measure: &HeadMeasure) -> Vec<(f64, f64)> {
  let half = measure.half_width * CAP_COVER;

  vec![(-half, 0.0), (half, 0.0), (0.0, CAP_THICKNESS)]
}

/// How thick the one broad lock of a far-off head is, in metres: a cap's depth, not a
/// lock's.
const CAP_THICKNESS: f64 = 0.02;
