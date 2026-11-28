//! Hair: a shaped mass grown from a hairline, thickest at the crown and thin where it
//! meets the brow, with grooves that run the way the hair grows. The mass is a closed
//! shell over the skull (see `hair_shell`), and the long styles add the hair that falls
//! (see `hair_fall`).

use std::f64::consts::{PI, TAU};

use crate::detail::Detail;
use crate::math::Vec3;
use crate::shape::Shape;

use super::super::life_piece::LifePiece;
use super::hair_fall::falling_hair;
use super::hair_shell::{groove_at, shell};
use super::head_measure::HeadMeasure;

/// The styles a person's hair may be cut in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HairStyle {
  /// A short crop, close to the head.
  Crop,
  /// Shoulder-length, loose.
  Loose,
  /// Drawn back smooth, with a short tail at the nape.
  Tied,
  /// Drawn back, with a braided rope down the back.
  Plait,
  /// Receding, with hair at the sides and back only.
  Receding,
  /// A linen kerchief over the hair, tied at the nape.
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

  /// The hairline as a run of stops, each a place round the head from the face in radians
  /// and how far up the head the hair starts there, as a share of the half height.
  ///
  /// Every style but the coif starts high on the forehead, dips a little at the temples,
  /// comes down to a short sideburn in front of each ear, rises over the ear so no hair
  /// crosses it, and then falls away round the back of the head to the nape.
  fn stops(self) -> &'static [(f64, f64)] {
    match self {
      Self::Crop => &CROP_HAIRLINE,
      Self::Loose => &LOOSE_HAIRLINE,
      Self::Tied | Self::Plait => &DRAWN_HAIRLINE,
      Self::Receding => &RECEDING_HAIRLINE,
      Self::Coif => &COIF_HAIRLINE,
    }
  }
}

/// Where a short crop's hairline runs from the brow round to the nape.
const CROP_HAIRLINE: [(f64, f64); 9] = [
  (0.0, 0.42),
  (0.70, 0.40),
  (1.05, 0.30),
  (1.30, 0.14),
  (1.62, 0.30),
  (1.95, 0.22),
  (2.45, 0.02),
  (2.80, -0.28),
  (PI, -0.35),
];

/// A loose style's hairline: a touch lower over the ears, whose tops it falls over.
const LOOSE_HAIRLINE: [(f64, f64); 9] = [
  (0.0, 0.42),
  (0.70, 0.38),
  (1.05, 0.28),
  (1.32, 0.12),
  (1.62, 0.24),
  (1.95, 0.18),
  (2.45, 0.02),
  (2.80, -0.28),
  (PI, -0.72),
];

/// The hairline of a style drawn back: the same line, with the temples kept smooth.
const DRAWN_HAIRLINE: [(f64, f64); 9] = [
  (0.0, 0.42),
  (0.70, 0.41),
  (1.05, 0.32),
  (1.32, 0.16),
  (1.62, 0.31),
  (1.95, 0.23),
  (2.45, 0.02),
  (2.80, -0.28),
  (PI, -0.72),
];

/// A receding hairline: high across the forehead, so the top is bare and the hair is left
/// at the sides and the back.
const RECEDING_HAIRLINE: [(f64, f64); 9] = [
  (0.0, 0.66),
  (0.75, 0.60),
  (1.05, 0.42),
  (1.32, 0.20),
  (1.62, 0.32),
  (1.95, 0.24),
  (2.45, 0.02),
  (2.80, -0.28),
  (PI, -0.35),
];

/// A coif's hem: a linen kerchief sits lower on the brow than hair does, and its hem runs
/// above the ears and round to a knot at the nape.
const COIF_HAIRLINE: [(f64, f64); 8] = [
  (0.0, 0.34),
  (0.80, 0.31),
  (1.15, 0.27),
  (1.45, 0.33),
  (1.75, 0.28),
  (2.20, 0.0),
  (2.60, -0.30),
  (PI, -0.5),
];

/// How far the hairline wanders up and down as it runs round the head, as a share of the
/// half height: a centimetre or so, so the edge reads as clumps of hair and not a cut.
const CLUMP_WOBBLE: f64 = 0.011;

/// How much of [`CLUMP_WOBBLE`] a coif's hem wanders: a hem is sewn, not grown.
const HEM_WOBBLE: f64 = 0.35;

/// How far round from the face a stop of the hairline is, and how far up the head the hair
/// starts there: `from_face` is never negative, so a style's stops need only run from the
/// face round to the nape.
#[must_use]
pub(super) fn hairline_up(style: HairStyle, azimuth: f64) -> f64 {
  let stops = style.stops();
  let turn = azimuth.rem_euclid(TAU);
  let from_face = if turn > PI { TAU - turn } else { turn };
  let last = stops.len().saturating_sub(2);
  let at = (0..=last)
    .find(|&at| from_face <= stops[at + 1].0)
    .unwrap_or(last);
  let (first_angle, first_up) = stops[at];
  let (next_angle, next_up) = stops[(at + 1).min(stops.len() - 1)];
  let span = (next_angle - first_angle).max(LEAST_SPAN);
  let share = ((from_face - first_angle) / span).clamp(0.0, 1.0);
  // A smooth step, so the hairline has no corners where two stops meet.
  let smooth = share * share * (3.0 - 2.0 * share);
  let wobble = clump(azimuth)
    * if style == HairStyle::Coif {
      HEM_WOBBLE
    } else {
      1.0
    };

  first_up + (next_up - first_up) * smooth + CLUMP_WOBBLE * wobble
}

/// The least gap between two stops of a hairline, in radians.
const LEAST_SPAN: f64 = 1e-6;

/// A number from -1 to 1 that runs round the head with `azimuth`: the clumps of hair that
/// make the hairline uneven. Two waves of different lengths, so the pattern has no
/// obvious repeat, both with a whole number of wavelengths round the head so it closes.
fn clump(azimuth: f64) -> f64 {
  0.6 * (7.0 * azimuth + 0.4).sin() + 0.4 * (11.0 * azimuth + 2.2).sin()
}

/// The hair of one head, in `style`, and how much of the paint's colour each corner of it
/// keeps: the grooves between the strands are darkened there.
pub(super) fn hair(
  measure: &HeadMeasure,
  style: HairStyle,
  detail: &Detail,
) -> (Shape, impl Fn(Vec3) -> f64) {
  let mut shape = shell(measure, style, detail);

  shape.merge(&falling_hair(measure, style, detail));

  let head = *measure;

  (shape, move |point| {
    1.0 - GROOVE_DARKNESS * groove_at(&head, style, point)
  })
}

/// How much darker the bottom of a groove is than the ridge beside it: a seventh, which
/// reads as a shadow between strands without looking painted on.
const GROOVE_DARKNESS: f64 = 0.14;
