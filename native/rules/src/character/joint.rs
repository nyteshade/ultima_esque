//! The hinges of the figure.

/// A hinge of the figure, or the body they all hang from. `0` is the limb on the figure's
/// -x side and `1` the one on its +x side, in the order character.js makes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Joint {
  /// The whole figure above the ground: it leans, sways and bobs.
  Body,
  /// A hip: where a thigh hangs from the body.
  Hip0,
  /// A knee: where a shin hangs from its thigh.
  Knee0,
  /// See [`Joint::Hip0`].
  Hip1,
  /// See [`Joint::Knee0`].
  Knee1,
  /// A shoulder: where an upper arm hangs from the body.
  Shoulder0,
  /// An elbow: where a forearm hangs from its upper arm.
  Elbow0,
  /// See [`Joint::Shoulder0`].
  Shoulder1,
  /// See [`Joint::Elbow0`].
  Elbow1,
  /// The middle of the cloak, which it swings about.
  Cloak,
}

/// Every joint, each after the joint it hangs from, in the order character.js makes them.
pub const JOINTS: [Joint; 10] = [
  Joint::Body,
  Joint::Hip0,
  Joint::Knee0,
  Joint::Hip1,
  Joint::Knee1,
  Joint::Shoulder0,
  Joint::Elbow0,
  Joint::Shoulder1,
  Joint::Elbow1,
  Joint::Cloak,
];

/// How far each hip is from the middle of the body, in meters. Same value as `side * 0.1`.
const HIP_OUT: f64 = 0.1;
/// Length of a thigh and of a shin, in meters, from joint to joint. Same value as
/// `LEG_HALF` in character.js.
pub(super) const LEG_HALF: f64 = 0.44;
/// Height of a boot, in meters, from its sole to its top. Same value as `BOOT_HEIGHT` in
/// character.js.
pub(super) const BOOT_HEIGHT: f64 = 0.1;
/// How far below the ankle or wrist the middle of a boot or hand is, in meters. Same
/// value as `END_DROP` in character.js.
pub(super) const END_DROP: f64 = 0.03;
/// Half of a length is the length over this: the middle of a limb's half, of a boot.
pub(super) const HALVES: f64 = 2.0;
/// How far below the ankle a boot's sole is, in meters: to its middle, then half of it.
/// Same sum as `SOLE_BELOW_ANKLE` in character.js.
pub(super) const SOLE_BELOW_ANKLE: f64 = END_DROP + BOOT_HEIGHT / HALVES;
/// Thickness of a thigh, as a radius in meters. Same value as `LEG_RADIUS` in character.js.
pub(super) const LEG_RADIUS: f64 = 0.075;
/// Length of a boot from heel to toe, in meters. Same value as `BOOT_LENGTH`.
pub(super) const BOOT_LENGTH: f64 = 0.27;
/// How far forward of the ankle a boot's middle is, in meters. Same value as
/// `BOOT_FORWARD`.
pub(super) const BOOT_FORWARD: f64 = 0.06;
/// Height of the hips above the soles, in meters: a thigh, a shin and what the boot adds
/// under the ankle, so that the soles are at the figure's own zero, which is what is put
/// on the ground. Same sum as `HIP_HEIGHT` in character.js.
pub(super) const HIP_HEIGHT: f64 = LEG_HALF + LEG_HALF + SOLE_BELOW_ANKLE;
/// Height of the shoulders above the soles, in meters. Same value as the `1.48`.
const SHOULDER_HEIGHT: f64 = 1.48;
/// How far each shoulder is from the middle of the body, in meters. Same value as
/// `side * 0.25`.
const SHOULDER_OUT: f64 = 0.25;
/// Length of an upper arm and of a forearm, in meters. Same value as the `0.3`.
pub(super) const ARM_HALF: f64 = 0.3;
/// Where the middle of the cloak is: up from the soles and behind the spine, in meters.
/// Same values as the cloak's `0, 1.08, -0.15`.
const CLOAK_HEIGHT: f64 = 1.08;
/// See [`CLOAK_HEIGHT`].
const CLOAK_BEHIND: f64 = -0.15;

impl Joint {
  /// Where this joint is in [`JOINTS`].
  #[must_use]
  pub const fn index(self) -> usize {
    match self {
      Self::Body => 0,
      Self::Hip0 => 1,
      Self::Knee0 => 2,
      Self::Hip1 => 3,
      Self::Knee1 => 4,
      Self::Shoulder0 => 5,
      Self::Elbow0 => 6,
      Self::Shoulder1 => 7,
      Self::Elbow1 => 8,
      Self::Cloak => 9,
    }
  }

  /// The joint this one hangs from; `None` for the body, which stands on the ground.
  #[must_use]
  pub fn parent(self) -> Option<Self> {
    match self {
      Self::Body => None,
      Self::Hip0 | Self::Hip1 | Self::Shoulder0 | Self::Shoulder1 | Self::Cloak => Some(Self::Body),
      Self::Knee0 => Some(Self::Hip0),
      Self::Knee1 => Some(Self::Hip1),
      Self::Elbow0 => Some(Self::Shoulder0),
      Self::Elbow1 => Some(Self::Shoulder1),
    }
  }

  /// Where the hinge is, in meters from the joint it hangs from: x to the figure's +x
  /// side, y up, z the way it faces.
  #[must_use]
  pub fn pivot(self) -> [f64; 3] {
    match self {
      Self::Body => [0.0, 0.0, 0.0],
      Self::Hip0 => [-HIP_OUT, HIP_HEIGHT, 0.0],
      Self::Hip1 => [HIP_OUT, HIP_HEIGHT, 0.0],
      Self::Knee0 | Self::Knee1 => [0.0, -LEG_HALF, 0.0],
      Self::Shoulder0 => [-SHOULDER_OUT, SHOULDER_HEIGHT, 0.0],
      Self::Shoulder1 => [SHOULDER_OUT, SHOULDER_HEIGHT, 0.0],
      Self::Elbow0 | Self::Elbow1 => [0.0, -ARM_HALF, 0.0],
      Self::Cloak => [0.0, CLOAK_HEIGHT, CLOAK_BEHIND],
    }
  }

  /// A short name for the joint, as the character fixture writes it.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Body => "body",
      Self::Hip0 => "hip0",
      Self::Knee0 => "knee0",
      Self::Hip1 => "hip1",
      Self::Knee1 => "knee1",
      Self::Shoulder0 => "shoulder0",
      Self::Elbow0 => "elbow0",
      Self::Shoulder1 => "shoulder1",
      Self::Elbow1 => "elbow1",
      Self::Cloak => "cloak",
    }
  }
}
