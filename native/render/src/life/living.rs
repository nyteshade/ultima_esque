//! One living thing as a frame draws it.

use models::LifeKind;
use rules::character::FigurePose;

use super::bone_turn::BoneTurn;

/// How a living thing's bones are posed for a frame.
#[derive(Debug, Clone, PartialEq)]
pub enum LivingPose {
  /// A person, posed as `rules::character::animate` poses the figure.
  Figure(FigurePose),
  /// Any kind, each bone turned as given in the order of its bones; bones past the end
  /// of the list rest.
  Bones(Vec<BoneTurn>),
}

/// One living thing for one frame: what it is, where it stands, how it is turned and
/// posed, and what it wears. Places are in metres with x east, y up from sea level and z
/// south, as the camera's are; they need not be wrapped onto the map.
#[derive(Debug, Clone, PartialEq)]
pub struct Living {
  /// What it is.
  pub kind: LifeKind,
  /// Which of its kind's models it is drawn from: a person's hair style
  /// (`models::HairStyle::number`), and 0 for every other kind, which has one model.
  pub variant: u8,
  /// Where its own origin is (the soles of a person, the middle of a bird).
  pub at: [f64; 3],
  /// Which way it faces, in radians about the vertical (0 faces south, a quarter turn
  /// east), then how far it is tipped nose-down about its own x and rolled about its own
  /// z: three.js's `rotation` in the order `YXZ`.
  pub turn: [f64; 3],
  /// How much it is stretched along its own x, y and z: a person's girth and height, an
  /// animal's size against its kind's.
  pub size: [f64; 3],
  /// How its bones are posed.
  pub pose: LivingPose,
  /// The colour of each dye slot, in the order of `models::Dye::SLOTS`: linear red,
  /// green and blue, and how strongly what glows on it glows (only the accent's counts).
  pub dyes: [[f64; 4]; 7],
  /// Which of its kind's pieces it has: `models::LifePiece::mask`.
  pub pieces: u32,
}
