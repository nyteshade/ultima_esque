//! The proportions the carved figures are built to: the canon of seven and a half heads.
//!
//! This is the canon of academic figure drawing for an adult of ordinary build (Paul
//! Richer, *Canon des proportions du corps humain*, 1890; the same one Loomis teaches
//! as the "normal" figure): the whole height is seven and a half times the height of
//! the head, and every other measure is a fraction of a head. Lengths along the body
//! are given from the crown down, in heads; widths and depths as half-measures, in
//! heads.

/// Heads in the height of the figure.
pub(super) const HEADS: f64 = 7.5;

/// From the crown to the chin: one head, by definition.
pub(super) const CHIN: f64 = 1.0;

/// From the crown to the line of the shoulders: a third of a head below the chin.
pub(super) const SHOULDERS: f64 = 1.35;

/// From the crown to the fullest part of the chest, at the nipples: two heads.
pub(super) const CHEST: f64 = 2.0;

/// From the crown to the waist, at the navel: three heads.
pub(super) const WAIST: f64 = 3.0;

/// From the crown to the crotch: three and three quarters, half the height.
pub(super) const CROTCH: f64 = 3.75;

/// From the crown to the middle of the knee: five and a half heads.
pub(super) const KNEE: f64 = 5.5;

/// From the crown to the ankle bone: a third of a head above the sole.
pub(super) const ANKLE: f64 = 7.15;

/// Half the width of the shoulders: the shoulders are two heads wide.
pub(super) const SHOULDER_HALF: f64 = 1.0;

/// Half the width of the chest under the arms.
pub(super) const CHEST_HALF: f64 = 0.82;

/// Half the width of the waist.
pub(super) const WAIST_HALF: f64 = 0.62;

/// Half the width of the hips: the hips are a head and a half wide.
pub(super) const HIP_HALF: f64 = 0.75;

/// Half the depth of the chest from breastbone to spine.
pub(super) const CHEST_DEPTH_HALF: f64 = 0.5;

/// Half the depth of the body at the waist and the hips.
pub(super) const WAIST_DEPTH_HALF: f64 = 0.42;

/// Half the width of the head, and half its depth from brow to nape.
pub(super) const HEAD_HALF: (f64, f64) = (0.33, 0.4);

/// Length of the upper arm from the shoulder to the elbow: a head and a half.
pub(super) const UPPER_ARM: f64 = 1.5;

/// Length of the hand from the wrist to the fingertips: three quarters of a head.
pub(super) const HAND: f64 = 0.75;

/// Length of the foot: a head and a ninth.
pub(super) const FOOT: f64 = 1.1;

/// The radius of the thigh at the hip, at the knee, of the calf at its fullest and of
/// the ankle.
pub(super) const LEG_RADII: [f64; 4] = [0.36, 0.26, 0.25, 0.15];

/// The radius of the arm at the shoulder, at the elbow and at the wrist.
pub(super) const ARM_RADII: [f64; 3] = [0.22, 0.18, 0.13];
