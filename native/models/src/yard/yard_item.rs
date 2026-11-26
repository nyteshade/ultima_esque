//! Every thing that stands in a yard.

use crate::detail::{Detail, Modelled};
use crate::model::Model;

use super::{
  cart, fence, fountain, hedge, lamp, paving, plot, seat, stall, statue, washing, well, woodpile,
};

/// One thing that stands in a street, a green or a castle yard, with the measures that
/// vary, in metres. Colours are three sRGB bytes. Each is built with its middle over the
/// origin, standing on y = 0, its front to the south.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum YardItem {
  /// A stone well under a small roof, with a windlass.
  Well,
  /// A fountain in a round basin.
  Fountain,
  /// A market stall under an awning, served from its north side.
  Stall {
    /// Colour of the awning.
    awning: [u8; 3],
  },
  /// A two-wheeled cart, its shafts to the south.
  Cart,
  /// A street lamp on a post.
  Lamp,
  /// A post-and-rail fence running along x.
  Fence {
    /// Its length.
    length: f64,
  },
  /// A clipped hedge.
  Hedge {
    /// Its size along x.
    width: f64,
    /// Its size along z.
    depth: f64,
  },
  /// A stretch of paving, level with the ground.
  Paving {
    /// Its size along x.
    width: f64,
    /// Its size along z.
    depth: f64,
    /// Colour of the stones.
    color: [u8; 3],
  },
  /// A fenced vegetable plot.
  Plot {
    /// Its size along x.
    width: f64,
    /// Its size along z.
    depth: f64,
  },
  /// A washing line between two poles, running along x.
  Washing {
    /// Its length.
    length: f64,
  },
  /// A stack of split firewood.
  Woodpile,
  /// A bench to sit on, with or without a back.
  Seat {
    /// True for a bench with a back.
    backed: bool,
  },
  /// A stone statue on a pedestal.
  Statue,
}

impl YardItem {
  /// One of each at a usual size, for lists and sweeps.
  pub const SAMPLES: [Self; 13] = [
    Self::Well,
    Self::Fountain,
    Self::Stall {
      awning: [0xb5, 0x48, 0x3a],
    },
    Self::Cart,
    Self::Lamp,
    Self::Fence { length: 12.0 },
    Self::Hedge {
      width: 14.0,
      depth: 1.2,
    },
    Self::Paving {
      width: 9.0,
      depth: 12.0,
      color: [0xa8, 0x9a, 0x78],
    },
    Self::Plot {
      width: 7.0,
      depth: 5.0,
    },
    Self::Washing { length: 5.0 },
    Self::Woodpile,
    Self::Seat { backed: true },
    Self::Statue,
  ];

  /// A plain name for the thing, for lists and file names.
  #[must_use]
  pub fn name(&self) -> &'static str {
    match self {
      Self::Well => "well",
      Self::Fountain => "fountain",
      Self::Stall { .. } => "stall",
      Self::Cart => "cart",
      Self::Lamp => "lamp",
      Self::Fence { .. } => "fence",
      Self::Hedge { .. } => "hedge",
      Self::Paving { .. } => "paving",
      Self::Plot { .. } => "plot",
      Self::Washing { .. } => "washing",
      Self::Woodpile => "woodpile",
      Self::Seat { .. } => "seat",
      Self::Statue => "statue",
    }
  }
}

impl Modelled for YardItem {
  fn model(&self, detail: Detail) -> Model {
    match *self {
      Self::Well => well::build(detail),
      Self::Fountain => fountain::build(detail),
      Self::Stall { awning } => stall::build(awning, detail),
      Self::Cart => cart::build(detail),
      Self::Lamp => lamp::build(detail),
      Self::Fence { length } => fence::build(length, detail),
      Self::Hedge { width, depth } => hedge::build(width, depth, detail),
      Self::Paving {
        width,
        depth,
        color,
      } => paving::build(width, depth, color, detail),
      Self::Plot { width, depth } => plot::build(width, depth, detail),
      Self::Washing { length } => washing::build(length, detail),
      Self::Woodpile => woodpile::build(detail),
      Self::Seat { backed } => seat::build(backed, detail),
      Self::Statue => statue::build(detail),
    }
  }
}
