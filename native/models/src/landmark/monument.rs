//! Every landmark that is not a building.

use crate::detail::{Detail, Modelled};
use crate::landmark::kit::built_alike;
use crate::model::Model;

use super::{
  cave_mouth, menhir, mill_sails, pier, rowing_boat, ruins, scarecrow, shrine, signpost, waystone,
};

/// Length of one sail of a windmill from the windshaft to its tip, in metres. A small
/// tower mill carries sails of 8 to 10 m (a span of 16 to 20 m); the mill's tower is
/// planned so sails of this length clear the ground by a storey.
pub const MILL_SAIL_LENGTH: f64 = 8.0;

/// A landmark that is not a building. Each is built standing on y = 0 with its front to
/// the south.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Monument {
  /// One tall leaning standing stone inside a ring of seven lesser ones.
  Menhir,
  /// A bright upright ring on a stone plinth.
  Waystone,
  /// A post with a pointing board for each road that leaves: up to four ways, each an
  /// angle in radians (0 points south, growing toward the east).
  Signpost {
    /// Which way each board points; `None` for a board that is not there.
    ways: [Option<f64>; 4],
  },
  /// A scarecrow on a post.
  Scarecrow,
  /// The ruins of a stone hall: stumps of wall along the north and west of a flagged
  /// floor, with a doorway under half an arch facing south.
  Ruins,
  /// An outcrop of rock with a dark mouth under a leaning slab.
  CaveMouth,
  /// An open-air shrine: a ring of pillars on a round dais, round an obelisk.
  Shrine,
  /// A timber pier running out along +z from the origin, its deck above the water at
  /// y = 0, with what is waiting to be loaded on it.
  Pier,
  /// A rowing boat, floating at y = 0.
  RowingBoat,
  /// The four sails of a windmill, turning about the origin in the plane facing +z.
  MillSails,
}

impl Monument {
  /// One of each, for lists and sweeps.
  pub const ALL: [Self; 10] = [
    Self::Menhir,
    Self::Waystone,
    Self::Signpost {
      ways: [Some(0.0), Some(1.9), None, None],
    },
    Self::Scarecrow,
    Self::Ruins,
    Self::CaveMouth,
    Self::Shrine,
    Self::Pier,
    Self::RowingBoat,
    Self::MillSails,
  ];

  /// A plain name for the landmark, for lists and file names.
  #[must_use]
  pub fn name(&self) -> &'static str {
    match self {
      Self::Menhir => "menhir",
      Self::Waystone => "waystone",
      Self::Signpost { .. } => "signpost",
      Self::Scarecrow => "scarecrow",
      Self::Ruins => "ruins",
      Self::CaveMouth => "cave-mouth",
      Self::Shrine => "shrine",
      Self::Pier => "pier",
      Self::RowingBoat => "rowing-boat",
      Self::MillSails => "mill-sails",
    }
  }
}

impl Modelled for Monument {
  fn model(&self, detail: Detail) -> Model {
    built_alike(detail, |detail| self.built(detail))
  }
}

impl Monument {
  /// The landmark as its own builder makes it at `detail`, before a far level's
  /// stand-in is painted from the finer model.
  fn built(&self, detail: Detail) -> Model {
    match *self {
      Self::Menhir => menhir::build(detail),
      Self::Waystone => waystone::build(detail),
      Self::Signpost { ways } => signpost::build(ways, detail),
      Self::Scarecrow => scarecrow::build(detail),
      Self::Ruins => ruins::build(detail),
      Self::CaveMouth => cave_mouth::build(detail),
      Self::Shrine => shrine::build(detail),
      Self::Pier => pier::build(detail),
      Self::RowingBoat => rowing_boat::build(detail),
      Self::MillSails => mill_sails::build(detail),
    }
  }
}
