//! A walled market town.
//!
//! The plan is that of a small planted borough or bastide, at true scale. One main
//! street runs from the gate to the market place; a cross street runs along the
//! market's north side, and beyond it stand the town's own buildings: the common hall
//! on the main street's line, the church in its yard to one side, the inn with its
//! yard and stable to the other. Houses stand wall to wall along the main street, the
//! market's two sides and a back lane each side of the town, each on a burgage plot
//! that runs from its street back to a lane, so every yard has a back gate. Inside
//! the wall a lane is kept clear all the way round.

use rules::interiors::climate::Climate;

use crate::building::BuildingStyle;

use super::boundary::Fencing;
use super::defences::Defences;
use super::facing::Facing;
use super::patch::Patch;
use super::site::Site;
use super::site_builder::{OFF_STREET, SiteBuilder, WAY_BETWEEN};
use super::site_kind::SiteKind;

/// Size of a town over its wall, in metres. Same values as `w` and `d` of
/// `renderer/interiors/rooms/town.js`: 116 by 96, twelve tiles by ten, 1.1 hectares.
/// The smallest bastides and planted boroughs are of this size.
const SIZE: (f64, f64) = (116.0, 96.0);

/// Height and thickness of the town wall, in metres. Same values as the town's `h` in
/// town.js and `YARD_WALL_THICK` in `renderer/interiors/yard-sizes.js`; the world is
/// levelled for a wall of this size (`metadata/site-footprints.json`).
const WALL: (f64, f64) = (5.0, 1.2);

/// Colour of the wall's stone, and of the mud-plastered wall of a town in dry country.
/// The first is the same value as `wall` in town.js.
const WALL_STONE: ([u8; 3], [u8; 3]) = ([0xa9, 0xa5, 0x9b], [0xc2, 0xa8, 0x7c]);

/// Width of the lane kept clear inside the wall, in metres: the pomerium, by which the
/// watch reaches any stretch of the wall. Town charters kept it 3 to 6 m wide; 4 m
/// lets a walker and a barrow pass a tower's foot, which stands 2.4 m into it.
pub(super) const WALL_LANE: f64 = 4.0;

/// Width of the main street, in metres: two carts passing with a walker each side.
/// Medieval main streets are 6 to 10 m.
pub(super) const MAIN_STREET: f64 = 7.0;

/// Width of the cross street, in metres.
pub(super) const CROSS_STREET: f64 = 6.0;

/// Width of a back lane, in metres: one cart. Medieval lanes are 2 to 4 m.
pub(super) const BACK_LANE: f64 = 3.0;

/// The strip left unpaved between a street's setts and the house fronts, in metres:
/// the eavesdrip, where the rain off the roofs falls and runs away. It is a little
/// over [`OFF_STREET`], the least the game lets a wall stand from paving.
pub(super) const EAVESDRIP: f64 = OFF_STREET + 0.1;

/// The two shapes a market place is laid out in, each in metres across and from the
/// cross street's north side to the head of the main street: a square before the
/// common hall, and a market street, the main street widened to twice its width for
/// the stalls. Market squares of small towns are 20 to 40 m across; market streets
/// are 12 to 20 m wide.
const MARKETS: [(f64, f64); 2] = [(28.0, 24.0), (16.0, 30.0)];

/// Depth of a burgage plot on the main street, in metres, from the house's front to
/// the back lane. A row house is 5 to 6 m wide (a perch of 5.03 m, to a perch and a
/// fifth) and 10.5 to 12 m deep, which leaves a yard of 13 m or more. Plots of real
/// boroughs run 20 to 40 m back (Monpazier's are 8 by 24 m); here the wall holds them
/// to the short end of that.
pub(super) const MAIN_PLOT: f64 = 25.0;

/// The least depth of the ground north of the cross street, in metres: the inn's own
/// depth (9 m), room to turn a cart behind it and the stable (12 m).
const CIVIC_DEPTH: f64 = 24.0;

/// How much deeper than [`CIVIC_DEPTH`] that ground may be, in metres, town by town.
const CIVIC_DEEPER: f64 = 4.0;

/// Colour of the streets' setts and of the market's flags. Same values as the default
/// paving in `renderer/interiors/yard/paving.js` and the square in town.js.
pub(super) const PAVING: ([u8; 3], [u8; 3]) = ([0xa8, 0x9a, 0x78], [0xbd, 0xb3, 0x9a]);

/// What a town is laid out from: the lines its streets run on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct TownPlan {
  /// The ground inside the lane that runs inside the wall.
  pub(super) blocks: Patch,
  /// The north side of the cross street, in metres south of the town's middle.
  pub(super) cross: f64,
  /// 1 when the church stands west of the common hall and the inn east, -1 for the
  /// other way about.
  pub(super) flip: f64,
  /// The size of the market place, across and along the main street's line.
  pub(super) market: (f64, f64),
  /// Which side of the main street is the built-up quarter, where three rows of
  /// houses stand on short plots between two lanes: 1 for the east, -1 for the west.
  /// The other side keeps its long burgage plots and gardens.
  pub(super) dense: f64,
  /// The way the town builds.
  pub(super) style: BuildingStyle,
  /// The country it stands in.
  pub(super) climate: Climate,
}

impl TownPlan {
  /// The market place.
  pub(super) fn market(&self) -> Patch {
    Patch::between(
      (-self.market.0 / 2.0, self.cross),
      (self.market.0 / 2.0, self.cross + self.market.1),
    )
  }
}

impl SiteBuilder {
  /// Lays the streets of a town: the main street from the gate to the market, the
  /// market, the cross street, a back lane each side, and the lane inside the wall.
  fn town_streets(&mut self, plan: &TownPlan, inside: &Patch, gate_south: f64) {
    let blocks = plan.blocks;
    let market = plan.market();
    self.pave(
      &Patch::between(
        (-MAIN_STREET / 2.0, market.south),
        (MAIN_STREET / 2.0, gate_south),
      ),
      PAVING.0,
    );
    self.pave(
      &Patch::between(
        (blocks.west, plan.cross),
        (blocks.east, plan.cross + CROSS_STREET),
      ),
      PAVING.0,
    );
    self.pave(&market, PAVING.1);

    // The lane inside the wall is trodden earth: kept clear, not paved.
    for strip in [
      Patch {
        south: blocks.north,
        ..*inside
      },
      Patch {
        north: blocks.south,
        ..*inside
      },
      Patch {
        east: blocks.west,
        ..*inside
      },
      Patch {
        west: blocks.east,
        ..*inside
      },
    ] {
      self.keep_clear(strip);
    }
  }
}

impl Site {
  /// A walled market town, varied by `seed` and built the way `climate` builds: a main
  /// street from the gatehouse to a paved market place with a fountain or a well and
  /// stalls, the common hall facing down it, a church in its yard and an inn with its
  /// yard and stable beside the hall, rows of houses on burgage plots with gardens
  /// behind, a smithy by the gate, and a wall with towers, stairs up to its walk and a
  /// lane inside it.
  /// `seed` decides how far up the town the market lies, which side the church is on,
  /// and what every plot and yard holds.
  #[must_use]
  pub fn town(seed: u32, climate: Climate) -> Self {
    let mut builder = SiteBuilder::new(SiteKind::Town, SIZE.0, SIZE.1, seed);
    let style = BuildingStyle::of_climate(climate, seed);

    builder.fencing = Fencing::Pales;

    let defences = Defences {
      half_width: SIZE.0 / 2.0,
      half_depth: SIZE.1 / 2.0,
      height: WALL.0,
      thickness: WALL.1,
      stone: if style.flat {
        WALL_STONE.1
      } else {
        WALL_STONE.0
      },
      style: BuildingStyle::CASTLE,
    };
    let inside = defences.inside();
    let blocks = inside.grown(-WALL_LANE);
    let gate_reach = builder.defences(&defences);
    let flip = if builder.chance(0.5) { -1.0 } else { 1.0 };
    let deeper = (builder.roll() * CIVIC_DEEPER).round();
    let market = builder.pick(&MARKETS, MARKETS[0]);
    let dense = if builder.chance(0.5) { -1.0 } else { 1.0 };
    let plan = TownPlan {
      blocks,
      cross: blocks.north + CIVIC_DEPTH + deeper + EAVESDRIP,
      flip,
      market,
      dense,
      style,
      climate,
    };

    builder.town_streets(&plan, &inside, SIZE.1 / 2.0);
    builder.wall_stairs(
      &defences,
      &[Facing::North, Facing::East, Facing::South, Facing::West],
    );
    builder.town_civic(&plan);
    builder.town_rows(&plan, inside.south - gate_reach - WAY_BETWEEN);
    builder.town_market(&plan);
    builder.finish()
  }
}
