//! How big a head is, and where its features sit on it: the figures a grown man's and a
//! grown woman's head are built from, and the small variation that tells one person from
//! the next.

use crate::math::Vec3;
use crate::number::real;

/// A grown man's head from chin to crown, in metres. Adult heads measure 22 to 23 cm.
const MAN_HEIGHT: f64 = 0.226;
/// A grown woman's head from chin to crown, in metres.
const WOMAN_HEIGHT: f64 = 0.224;

/// A grown man's head across at its widest, in metres. Adult heads measure 14 to 15.5 cm.
const MAN_WIDTH: f64 = 0.152;
/// A grown woman's head across at its widest, in metres.
const WOMAN_WIDTH: f64 = 0.146;

/// A grown man's head from the brow to the back of the skull, in metres, before the brow
/// ridge and the back of the skull are pushed out: with those the head measures 20 cm,
/// which is what adult heads measure.
const MAN_DEPTH: f64 = 0.194;
/// A grown woman's head from the brow to the back of the skull, in metres, before those
/// pushes.
const WOMAN_DEPTH: f64 = 0.192;

/// Where the chin is above the soles, in metres: the neck's top, less a little, so the
/// head sits on the shoulders as the figure's own does.
const CHIN_ABOVE_SOLES: f64 = 1.585;

/// How far the middle of the head is in front of the body's middle line, in metres: a
/// head sits a little forward of the spine.
const HEAD_FORWARD: f64 = 0.012;

/// The eye line, as a share of the head's height above the chin: half way up, as every
/// grown head measures.
const EYE_LINE_SHARE: f64 = 0.5;

/// How far above the eye line the brow ridge stands, in metres.
const BROW_ABOVE_EYE: f64 = 0.020;

/// The width of one eye, in metres: about 3 cm, and the head is five of them across.
const EYE_WIDTH: f64 = 0.030;

/// The gap between the eyes, as a share of an eye's width: one eye wide.
const EYES_APART_SHARE: f64 = 1.0;

/// Where the base of the nose is, as a share of the way from the brow to the chin.
const NOSE_BASE_SHARE: f64 = 0.75;

/// The nose's width across the nostril wings, in metres.
const NOSE_WIDTH: f64 = 0.035;

/// Where the line between the lips is, as a share of the way from the base of the nose
/// to the chin: a third.
const MOUTH_LINE_SHARE: f64 = 1.0 / 3.0;

/// The mouth's width, as a share of the distance between the pupils: about as wide.
const MOUTH_WIDTH_SHARE: f64 = 1.0;

/// How tall an ear is, in metres: from the brow line to the base of the nose.
const EAR_HEIGHT: f64 = 0.060;

/// How far behind the middle of the head an ear is set, in metres.
const EAR_BEHIND: f64 = 0.012;

/// A grown man's neck across, in metres. Adult necks measure 11 to 13 cm.
const MAN_NECK: f64 = 0.125;
/// A grown woman's neck across, in metres.
const WOMAN_NECK: f64 = 0.115;

/// How much a person's own number may move any measure, as a share: three parts in a
/// hundred, which is the spread of grown heads of one sex.
const VARIATION: f64 = 0.012;

/// How many different values a measure takes as a person's number changes: enough that
/// a crowd does not look cast from one mould.
const STEPS: u64 = 97;

/// One person's head, in metres, in the figure's own space: x east, y up from the soles,
/// z south (the way the figure faces).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeadMeasure {
  /// The middle of the head, between the ears and half way up.
  pub centre: Vec3,
  /// Half the head across, at its widest.
  pub half_width: f64,
  /// Half the head from chin to crown.
  pub half_height: f64,
  /// Half the head from the brow to the back of the skull.
  pub half_depth: f64,
  /// How far above the soles the chin is.
  pub chin: f64,
  /// How far above the soles the eyes are.
  pub eye_line: f64,
  /// How far above the soles the brow ridge is.
  pub brow_line: f64,
  /// How far above the soles the base of the nose is.
  pub nose_base: f64,
  /// How far above the soles the line between the lips is.
  pub mouth_line: f64,
  /// How far each eye is from the middle of the face.
  pub eye_apart: f64,
  /// The width of one eye.
  pub eye_width: f64,
  /// The nose's width across the nostril wings.
  pub nose_width: f64,
  /// The mouth's width, corner to corner.
  pub mouth_width: f64,
  /// How tall an ear is.
  pub ear_height: f64,
  /// The neck's width across.
  pub neck_width: f64,
}

impl HeadMeasure {
  /// The head of the person whose number is `number`: a man's or a woman's figures, moved
  /// a little by the number so that no two people are cast from one mould. `woman` picks
  /// the figures.
  #[must_use]
  pub fn of(number: u64, woman: bool) -> Self {
    let (height, width, depth, neck) = if woman {
      (WOMAN_HEIGHT, WOMAN_WIDTH, WOMAN_DEPTH, WOMAN_NECK)
    } else {
      (MAN_HEIGHT, MAN_WIDTH, MAN_DEPTH, MAN_NECK)
    };
    // Each measure takes its own step of the number, so they do not all grow together.
    let vary = |step: u64| {
      let place = usize::try_from((number.wrapping_add(step)) % STEPS).unwrap_or(0);
      let turn = real(place) / real(usize::try_from(STEPS - 1).unwrap_or(1));

      1.0 + VARIATION * (turn * 2.0 - 1.0)
    };
    let height = height * vary(0);
    let width = width * vary(1);
    let depth = depth * vary(2);
    let neck_width = neck * vary(3);
    let chin = CHIN_ABOVE_SOLES;
    let eye_line = chin + height * EYE_LINE_SHARE;
    let brow_line = eye_line + BROW_ABOVE_EYE;
    let nose_base = brow_line + (chin - brow_line) * NOSE_BASE_SHARE;
    let mouth_line = nose_base + (chin - nose_base) * MOUTH_LINE_SHARE;
    let eye_apart = EYE_WIDTH * (1.0 + EYES_APART_SHARE) / 2.0;

    Self {
      centre: Vec3::new(0.0, chin + height / 2.0, HEAD_FORWARD),
      half_width: width / 2.0,
      half_height: height / 2.0,
      half_depth: depth / 2.0,
      chin,
      eye_line,
      brow_line,
      nose_base,
      mouth_line,
      eye_apart,
      eye_width: EYE_WIDTH,
      nose_width: NOSE_WIDTH,
      mouth_width: eye_apart * 2.0 * MOUTH_WIDTH_SHARE,
      ear_height: EAR_HEIGHT,
      neck_width,
    }
  }

  /// Where an ear's middle is, on the figure's `side` (+1 for its +x side), in metres.
  #[must_use]
  pub fn ear_at(&self, side: f64) -> Vec3 {
    Vec3::new(
      self.half_width * side,
      self.brow_line - self.ear_height / 2.0,
      self.centre.z - EAR_BEHIND,
    )
  }

  /// Where an eye's middle is, on the figure's `side`, in metres.
  #[must_use]
  pub fn eye_at(&self, side: f64) -> Vec3 {
    Vec3::new(
      self.eye_apart * side,
      self.eye_line,
      self.centre.z + self.half_depth * EYE_FORWARD_SHARE,
    )
  }

  /// The crown's height above the soles, in metres.
  #[must_use]
  pub fn crown(&self) -> f64 {
    self.chin + self.half_height * 2.0
  }
}

/// How far forward of the head's middle an eye's middle sits, as a share of the head's
/// half depth: the eyes are set in the front of the skull.
const EYE_FORWARD_SHARE: f64 = 0.62;
