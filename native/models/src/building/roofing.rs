//! What a roof is covered with, piece by piece.

use crate::mesh::Surface;

use super::building_plan::BuildingPlan;
use super::roof_units::UNIT_TONES;

/// What a roof is covered with. [`Surface`] says how the covering takes the light; this
/// says what it is laid from, which decides the size of each piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Roofing {
  /// A coat of long straw or reed.
  Thatch,
  /// Plain clay tiles hung on pegs.
  ClayTile,
  /// Split slates nailed to battens.
  Slate,
  /// Cleft oak or pine shakes.
  Shingle,
  /// Split sandstone flags, as moorland and tower roofs have.
  StoneFlag,
  /// Sheets of lead dressed over wooden rolls.
  Lead,
  /// Beaten earth or lime on a flat roof.
  Earth,
}

/// The size of one piece of a roof's covering, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RoofUnit {
  /// Its width along the eaves.
  pub(super) width: f64,
  /// The gauge: how much of its length shows below the piece above.
  pub(super) gauge: f64,
  /// Its thickness at the tail.
  pub(super) thickness: f64,
  /// How far widths wander from piece to piece, as a share: none for moulded tiles,
  /// much for split stone.
  pub(super) wander: f64,
}

/// A plain clay tile: 6½ by 10½ inches (the size fixed by statute in England in 1477),
/// hung at a 4-inch gauge, half an inch thick.
const CLAY_TILE: RoofUnit = RoofUnit {
  width: 0.165,
  gauge: 0.1,
  thickness: 0.013,
  wander: 0.0,
};

/// A large slate: a "duchess" of 24 by 12 inches laid with a 3-inch lap, so (24 - 3) / 2
/// = 10½ inches show; a quarter of an inch thick with its bed. Random widths were usual.
const SLATE: RoofUnit = RoofUnit {
  width: 0.305,
  gauge: 0.265,
  thickness: 0.008,
  wander: 0.25,
};

/// A cleft shake: 24 inches long laid at 7½ inches to the weather, 6 to 8 inches wide,
/// five eighths of an inch at the butt.
const SHINGLE: RoofUnit = RoofUnit {
  width: 0.18,
  gauge: 0.19,
  thickness: 0.016,
  wander: 0.3,
};

/// A sandstone flag: about 18 inches wide showing a foot, over an inch thick.
const STONE_FLAG: RoofUnit = RoofUnit {
  width: 0.45,
  gauge: 0.3,
  thickness: 0.03,
  wander: 0.35,
};

/// A bay of lead between two rolls: sheets were cast about 2 feet wide and laid in
/// lengths of 7 feet between drips; an eighth of an inch thick, shown as the 6 mm of a
/// dressed edge.
const LEAD_BAY: RoofUnit = RoofUnit {
  width: 0.6,
  gauge: 2.1,
  thickness: 0.006,
  wander: 0.0,
};

impl Roofing {
  /// The size of one piece, or `None` for a covering that is not laid in pieces.
  pub(super) fn unit(self) -> Option<RoofUnit> {
    match self {
      Self::ClayTile => Some(CLAY_TILE),
      Self::Slate => Some(SLATE),
      Self::Shingle => Some(SHINGLE),
      Self::StoneFlag => Some(STONE_FLAG),
      Self::Lead => Some(LEAD_BAY),
      Self::Thatch | Self::Earth => None,
    }
  }
}

/// How much of a tail's face is counted dark in a covering's mean tone, as a share. The
/// face looks down the slope: seen from the eaves' side it has the sky's light alone
/// (two thirds darker than the top), seen from above it does not show at all. A round
/// cap painted one colour is seen from every side, so it takes half of the two thirds.
const TAIL_SHADE: f64 = 1.0 / 3.0;

/// The gap between two pieces in a course, as a share of a piece's width: the same
/// finger's thickness in a 6-inch tile that `roof_units` lays them with. What shows in
/// it is the shadow between two tiles.
const GAP_SHARE: f64 = 0.024;

impl Roofing {
  /// The tone a roof of this covering has taken as a whole, as a factor on its paint. A
  /// roof laid in pieces has the middle of the tones its pieces range over, less what
  /// the tails' faces (a tail's thickness in every gauge, lit by the sky alone) and the
  /// gaps between pieces take from it; thatch and earth, whose strands and lumps wander
  /// evenly about the paint itself, have 1. A level that does not lay the roof piece by
  /// piece paints it this tone, so it does not change colour where the levels change.
  pub(super) fn mean_tone(self) -> f64 {
    match self.unit() {
      Some(unit) if self != Self::Lead => {
        f64::midpoint(UNIT_TONES.0, UNIT_TONES.1)
          * (1.0 - TAIL_SHADE * unit.thickness / unit.gauge - GAP_SHARE)
      }
      _ => 1.0,
    }
  }
}

impl BuildingPlan {
  /// What the roof is laid from. Tile roofs are clay where their colour is terracotta
  /// (more green than blue in it) and slate where it is grey, blue or plum.
  pub(super) fn roofing(&self) -> Roofing {
    let [_, green, blue] = self.materials.roof.color;

    match self.roof.cover {
      Surface::Thatch => Roofing::Thatch,
      Surface::Wood => Roofing::Shingle,
      Surface::Stone | Surface::Masonry => Roofing::StoneFlag,
      Surface::Metal => Roofing::Lead,
      Surface::Earth | Surface::Plaster => Roofing::Earth,
      _ if green > blue => Roofing::ClayTile,
      _ => Roofing::Slate,
    }
  }
}
