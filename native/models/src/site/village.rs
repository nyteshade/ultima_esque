//! A village: cottages round a green.
//!
//! The plan is a green village's: a lane comes in at the gateway and opens onto a
//! green with the well on it; the cottages stand round the green and along the lane,
//! each at the front of its toft with its croft running back to the boundary wall; a
//! barn stands in one corner by the gate and the corners hold orchard and common
//! beds.

use rules::interiors::climate::Climate;

use crate::building::{BuildingKind, BuildingStyle, DOOR_APPROACH};
use crate::yard::YardItem;

use super::apron::DOOR_GROUND;
use super::boundary::Fencing;
use super::curtain_wall::CurtainWall;
use super::facing::Facing;
use super::lot::Lot;
use super::patch::Patch;
use super::planting::{garden_tree, great_tree};
use super::site::{Site, SiteThing};
use super::site_builder::{OFF_STREET, SiteBuilder, WAY_BETWEEN};
use super::site_kind::SiteKind;
use super::toft::Tofts;
use super::tread::Worn;

/// Size of a village over its wall, in metres. Same values as `w` and `d` of
/// `renderer/interiors/rooms/village-green.js`: 70 by 60, seven tiles by six.
const SIZE: (f64, f64) = (70.0, 60.0);

/// Height and thickness of the dry-stone wall round a village, in metres. The browser
/// version's was 2 m high; a field wall is chest high, 1.2 m, and two feet thick.
const WALL: (f64, f64) = (1.2, 0.6);

/// Width of the gateway, in metres: a cart and a walker beside it. (The browser
/// version's gateway, `GATE_WIDTH`, was 7 m.)
const GATEWAY: f64 = 4.0;

/// Colour of the lane. Same value as the path in village-green.js.
const PATH: [u8; 3] = [0xa8, 0x9a, 0x78];

/// Colour of the wall. Same value as `wall` in village-green.js.
const WALL_STONE: [u8; 3] = [0x8e, 0x8a, 0x7c];

/// Size of the green, in metres across and along the lane's line. Greens of small
/// English green villages are 20 to 40 m across.
const GREEN: (f64, f64) = (26.0, 18.0);

/// How far north of the village's middle the green's middle lies, in metres: the lane
/// from the gateway needs more room than the crofts beyond the green.
const GREEN_NORTH: f64 = 2.0;

/// Width of a toft on the green's north side and on its east and west sides, in
/// metres. A toft is 10 to 15 m wide; a cottage here is up to 9.9 m long.
const TOFT: (f64, f64) = (14.0, 11.0);

/// How many tofts stand along the north side of the green, and along each of its east
/// and west sides.
const TOFTS: (usize, usize) = (3, 2);

/// Size of the pond on the green, in metres: a duck pond a cart's horse can be
/// watered at, a third of the green's width.
const POND: (f64, f64) = (8.0, 5.0);

/// Width of the path worn round the green before the cottage doors, in metres: two
/// neighbours passing.
const GREEN_PATH: f64 = 2.5;

/// Width of the lane from the gateway to the green, in metres: a cart's.
const LANE: f64 = 4.0;

/// The share of tofts with a cottage on them, and the fewest cottages a village has.
/// The first is the same value as in village-green.js; deserted tofts are a mark of
/// every surveyed medieval village.
const BUILT: (f64, usize) = (0.85, 5);

/// How many barns are drawn up, at most, to find one that fits the corner.
const BARN_TRIES: usize = 6;

/// How far apart the trees of the orchard and the beds of the common garden stand, in
/// metres.
const ORCHARD_PITCH: f64 = 6.0;

impl SiteBuilder {
  /// What stands on the green: the well, the pond, a great tree with a seat under it,
  /// a cart, the stocks and the notice board.
  fn village_green(&mut self, green: &Patch, climate: Climate) {
    let (x, z) = green.middle();
    let side = if self.chance(0.5) { -1.0 } else { 1.0 };
    let quarter = (green.width() / 4.0, green.depth() / 4.0);
    // The pond lies in one half of the green and the tree stands in the other; the
    // well is between them, toward the lane; the stocks and the notice board stand at
    // the lane's mouth, either side of it.
    let well_z = z + quarter.1 / 2.0 + self.wander(quarter.1 / 4.0);

    self.yard(
      YardItem::Pond {
        width: POND.0,
        depth: POND.1,
      },
      x + side * quarter.0,
      z - quarter.1 / 2.0,
      0.0,
    );
    self.yard(YardItem::Well, x - side * quarter.0 / 4.0, well_z, 0.0);
    if self.tree(
      great_tree(climate),
      x - side * quarter.0,
      z - quarter.1 / 2.0,
    ) {
      // The bench is built round the tree's own trunk.
      self.fixed(
        SiteThing::Yard(YardItem::TreeBench),
        x - side * quarter.0,
        z - quarter.1 / 2.0,
        0.0,
      );
    }

    self.yard(
      YardItem::Trough,
      x - side * quarter.0 / 4.0,
      well_z + quarter.1 / 2.0,
      0.0,
    );
    self.yard(
      YardItem::Seat { backed: false },
      x - side * quarter.0,
      z + quarter.1 / 2.0,
      0.0,
    );

    let turn = self.roll() * std::f64::consts::TAU;

    self.yard(YardItem::Cart, x + side * quarter.0, z + quarter.1, turn);
    self.yard(
      YardItem::Stocks,
      x - side * quarter.0,
      z + quarter.1 * 1.5,
      0.0,
    );
    self.yard(
      YardItem::NoticeBoard,
      x + side * quarter.0 / 2.0,
      z + quarter.1 * 1.6,
      0.0,
    );
  }

  /// The corners of a village: a barn in one by the gate, an orchard with a rick in
  /// each of the others, and beds of the common garden among the trees of one.
  fn village_corners(
    &mut self,
    ground: &Patch,
    rows: &Patch,
    green: &Patch,
    style: &BuildingStyle,
    climate: Climate,
  ) {
    let barn_side = if self.chance(0.5) { -1.0 } else { 1.0 };
    let barn = Patch::between(
      (
        barn_side * (green.east + WAY_BETWEEN),
        rows.south + WAY_BETWEEN,
      ),
      (
        barn_side * (ground.east - OFF_STREET),
        ground.south - OFF_STREET,
      ),
    );
    let barn_style = if style.flat {
      *style
    } else {
      BuildingStyle::BOARDED
    };

    let before = self.site.parts.len();

    // A barn is drawn up 14 to 20 m long and 7 to 9 m deep: one that fits its corner
    // is looked for.
    for _ in 0..BARN_TRIES {
      if self.site.parts.len() == before {
        self.range(
          &Lot::of_patch(&barn, Facing::North),
          &[(BuildingKind::Barn, barn_style)],
          0.0,
          0.0,
        );
      }
    }

    for (east, south) in [(-barn_side, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
      let corner = Patch::between(
        (
          east * (rows.east + WAY_BETWEEN),
          south * rows.south.abs().min(rows.north.abs()),
        ),
        (east * ground.east, south * ground.south),
      );
      let (x, z) = corner.middle();

      for (step_x, step_z) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
        let (at_x, at_z) = (x + step_x * ORCHARD_PITCH, z + step_z * ORCHARD_PITCH);

        if step_x * east > 0.0 && step_z * south > 0.0 {
          self.rick(at_x, at_z);
        } else if self.chance(0.5) {
          self.tree(garden_tree(climate), at_x, at_z);
        } else {
          self.yard(
            YardItem::Plot {
              width: ORCHARD_PITCH - WAY_BETWEEN,
              depth: ORCHARD_PITCH - WAY_BETWEEN,
            },
            at_x,
            at_z,
            0.0,
          );
        }
      }
    }
  }
}

impl Site {
  /// A village, varied by `seed` and built the way `climate` builds: up to nine
  /// cottages round a green and along the lane from the gateway, each on its toft with
  /// a yard and a croft behind (washing, firewood, beds, a rick, a byre, a fruit
  /// tree), a well, a great tree and a seat on the green, a barn by the gate, orchard
  /// and common beds in the corners, inside a low dry-stone wall. `seed` decides which
  /// tofts are built on, where each cottage stands on its toft and what each croft
  /// holds.
  #[must_use]
  pub fn village(seed: u32, climate: Climate) -> Self {
    let mut builder = SiteBuilder::new(SiteKind::Village, SIZE.0, SIZE.1, seed);
    let style = if climate == Climate::Temperate {
      BuildingStyle::VILLAGE
    } else {
      BuildingStyle::of_climate(climate, seed)
    };

    builder.fencing = Fencing::Hurdles;
    builder.wall(CurtainWall {
      half_width: SIZE.0 / 2.0,
      half_depth: SIZE.1 / 2.0,
      height: WALL.0,
      thickness: WALL.1,
      gap: (-GATEWAY / 2.0, GATEWAY / 2.0),
      toothed: false,
      stone: WALL_STONE,
    });

    let ground = Patch::about(
      0.0,
      0.0,
      SIZE.0 / 2.0 - WALL.1 - OFF_STREET,
      SIZE.1 / 2.0 - WALL.1 - OFF_STREET,
    );
    let green = Patch::about(0.0, -GREEN_NORTH, GREEN.0 / 2.0, GREEN.1 / 2.0);
    let north_half = TOFT.0 * crate::number::real(TOFTS.0) / 2.0;
    let side_north = green.north + DOOR_APPROACH + DOOR_GROUND + OFF_STREET;
    let side_south = side_north + TOFT.1 * crate::number::real(TOFTS.1);
    // The ground the rows of tofts cover, corner to corner.
    let rows = Patch::between((-north_half, green.north), (north_half, side_south));
    let total = TOFTS.0 + TOFTS.1 * 2 + 2;
    let mut built: Vec<bool> = (0..total).map(|_| builder.chance(BUILT.0)).collect();

    for flag in built.iter_mut().take(BUILT.1) {
      *flag = true;
    }

    builder.pave(
      &Patch::between((-LANE / 2.0, green.south), (LANE / 2.0, SIZE.1 / 2.0)),
      PATH,
    );

    let tofts = |patch: Patch, facing: Facing, count: usize| Tofts {
      lot: Lot::of_patch(&patch, facing),
      count,
      style,
      climate,
    };
    let (north, rest) = built.split_at(TOFTS.0);
    let (west, rest) = rest.split_at(TOFTS.1);
    let (east, lane) = rest.split_at(TOFTS.1);

    builder.tofts(
      &tofts(
        Patch::between(
          (-north_half, ground.north),
          (north_half, green.north - OFF_STREET),
        ),
        Facing::South,
        TOFTS.0,
      ),
      north,
    );

    for (side, flags, lane_flag) in [(-1.0, west, lane.first()), (1.0, east, lane.get(1))] {
      let facing = if side < 0.0 {
        Facing::East
      } else {
        Facing::West
      };

      builder.tofts(
        &tofts(
          Patch::between(
            (side * (green.east + OFF_STREET), side_north),
            (side * ground.east, side_south),
          ),
          facing,
          TOFTS.1,
        ),
        flags,
      );
      // A toft each side of the lane, its cottage facing across it.
      builder.tofts(
        &tofts(
          Patch::between(
            (
              side * (LANE / 2.0 + OFF_STREET + 0.1),
              green.south + WAY_BETWEEN,
            ),
            (side * green.east, ground.south),
          ),
          facing,
          1,
        ),
        &[lane_flag.copied().unwrap_or(true)],
      );
    }

    // The green is worn bare along the cottages' fronts, where everyone walks.
    for strip in [
      Patch {
        south: green.north + GREEN_PATH,
        ..green
      },
      Patch {
        east: green.west + GREEN_PATH,
        ..green
      },
      Patch {
        west: green.east - GREEN_PATH,
        ..green
      },
      Patch {
        north: green.south - GREEN_PATH,
        ..green
      },
    ] {
      builder.tread(&strip, Worn::Earth);
    }

    builder.village_green(&green, climate);
    builder.village_corners(&ground, &rows, &green, &style, climate);
    builder.finish()
  }
}
