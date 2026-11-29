//! Where a garment over the body's shoulders reaches, and where its top edge runs: the
//! body's own outline, which is the trunk's width or the deltoid's, and the line a shoulder
//! falls along. The tunic and the cloak are built to these, so that they round over the
//! shoulder instead of squaring off past it.

use super::body::{ARM_OUT, NECK, arm_profile_at, trunk_at};
use super::limbs::sleeve_reach_at;

/// How far a garment over the shoulders reaches to one side at `y` metres up, in metres:
/// the body's own outline, which is the trunk's half-width or the deltoid's outer edge
/// where the arm is wider, blended in over the armpit so that the cloth lies on the
/// shoulder's round instead of stepping out at the armpit's crease.
#[must_use]
pub(super) fn outline_at(y: f64) -> f64 {
  let (across, _) = trunk_at(y);
  let (radius, shift) = arm_profile_at(y);
  let union = across.max(ARM_OUT + shift + radius);
  let share = ((y - ARMPIT_FROM) / (ARMPIT_TO - ARMPIT_FROM)).clamp(0.0, 1.0);
  // A smooth step, so the cloth has no crease where the arm joins the shoulder.
  let share = share * share * (3.0 - 2.0 * share);

  across + (union - across) * share
}

/// The heights, in metres above the soles, between which a garment's outline passes from
/// the trunk's own width to the shoulder's: the armpit, where the arm leaves the body.
const ARMPIT_FROM: f64 = 1.44;
/// See [`ARMPIT_FROM`].
const ARMPIT_TO: f64 = 1.50;

/// Where a garment's top edge is at the throat, in metres above the soles: the base of the
/// neck, where the cloth is clasped or gathered.
pub(super) const THROAT: f64 = 1.545;

/// Where a garment's top edge is over the shoulder, in metres above the soles: the body's
/// own shoulder point, so that the cloth falls from the shoulder and not from a corner
/// past it.
pub(super) const SHOULDER: f64 = 1.495;

/// How far out the body's neck reaches, in metres: the half-width of the trunk at the base
/// of the neck, which is where a garment's top edge stops being level and starts to fall.
pub(super) const NECK_HALF: f64 = NECK / 2.0 * 1.25;

/// Where the body's shoulder point is, in metres from the middle: the furthest the body
/// reaches to the side at [`SHOULDER`].
pub(super) const SHOULDER_POINT: f64 = 0.230;

/// The height of a garment's top edge at `x` metres from the middle, in metres above the
/// soles: level at [`THROAT`] over the neck, falling in a straight line to [`SHOULDER`] at
/// the shoulder point, and level from there out. A real adult's shoulder falls at about 20
/// degrees, and this is the line a garment over it follows.
#[must_use]
pub(super) fn shoulder_line(x: f64) -> f64 {
  let out = x.abs();
  let share = ((out - NECK_HALF) / (SHOULDER_POINT - NECK_HALF)).clamp(0.0, 1.0);

  THROAT + (SHOULDER - THROAT) * share
}

/// How much room the cloak leaves between itself and the sleeve it lies over, in metres:
/// 1.3 cm, which is the cloth's own half-thickness and 6 mm of air besides.
const SLEEVE_CLEAR: f64 = 0.013;

/// How close two of the cloak's own reaches must come before they are blended into one,
/// in metres: a smooth turn instead of a crease where the cloth passes from the shoulder's
/// round out over the sleeve.
const BLEND: f64 = 0.006;

/// The heights between which the cloak comes back in past the cuff, in metres above the
/// soles: below the wrist there is no sleeve to clear, and the cloth falls in to the hem.
const UNDER_FROM: f64 = 0.76;
/// See [`UNDER_FROM`].
const UNDER_TO: f64 = 0.90;

/// The greater of two reaches, rounded off into one another over [`BLEND`] metres so that
/// the cloth has no crease where one takes over from the other.
fn merge(a: f64, b: f64) -> f64 {
  ((a + b + ((a - b) * (a - b) + BLEND * BLEND).sqrt()) / 2.0).max(a.max(b))
}

/// How far a cloak over the arms reaches to one side at `y` metres up, in metres, standing
/// `out` metres off the body: the body's own outline and the cloak's stand-off, or the
/// sleeve's own edge and room enough to lie over it, whichever is the wider. Below the
/// cuff, where there is no sleeve to clear, it comes back in to the body's outline.
#[must_use]
pub(super) fn cloak_across_at(y: f64, out: f64) -> f64 {
  let plain = outline_at(y) + out;
  let sleeve = sleeve_reach_at(y) + SLEEVE_CLEAR;
  let under = ((y - UNDER_FROM) / (UNDER_TO - UNDER_FROM)).clamp(0.0, 1.0);
  let under = under * under * (3.0 - 2.0 * under);

  plain + (merge(plain, sleeve) - plain) * under
}
