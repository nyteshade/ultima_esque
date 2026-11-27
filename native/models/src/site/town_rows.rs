//! A town's rows of houses and the lanes between them.

use crate::building::BuildingKind;

use super::facing::Facing;
use super::lot::Lot;
use super::patch::Patch;
use super::row::Row;
use super::site_builder::{SiteBuilder, WAY_BETWEEN};
use super::town::{BACK_LANE, CROSS_STREET, EAVESDRIP, MAIN_PLOT, MAIN_STREET, PAVING, TownPlan};

/// What a town's rows are built with: houses wall to wall.
const ROW_HOUSES: [BuildingKind; 1] = [BuildingKind::RowHouse];

/// The least depth of a plot, in metres: the deepest row house (12 m), the half metre
/// a wall keeps off a lane's paving, and a step.
const PLOT_LEAST: f64 = 13.0;

/// How many rows of houses stand between the main street and the wall on the side of
/// the long burgage plots, and how many in the built-up quarter.
const ROWS: (usize, usize) = (2, 3);

/// One side of a town south of its cross street, as the lines its rows stand on: each
/// row's front and rear, in metres out from the main street's middle line. Between one
/// row's rear and the next one's front runs a back lane.
fn ladder(plan: &TownPlan, side: f64) -> Vec<(f64, f64)> {
  let first = MAIN_STREET / 2.0 + EAVESDRIP;
  let between = BACK_LANE + EAVESDRIP;
  let last = plan.blocks.east;
  let rows = if side * plan.dense > 0.0 {
    ROWS.1
  } else {
    ROWS.0
  };
  // The long plots are the main street's; the built-up quarter shares its ground
  // equally between its rows.
  let lanes = crate::number::real(rows - 1);
  let depth = if rows == ROWS.0 {
    MAIN_PLOT
  } else {
    (last - first - between * lanes) / crate::number::real(rows)
  };

  (0..rows)
    .map(|row| {
      let front = first + crate::number::real(row) * (depth + between);

      (front, if row + 1 == rows { last } else { front + depth })
    })
    .collect()
}

impl SiteBuilder {
  /// Lays a town's rows of houses south of the cross street, and the lanes behind
  /// them, each side of the main street. Beside the market a row fronts the market
  /// itself, on plots that run back to the first lane far enough off; the lanes
  /// nearer than that end at a link lane into the market's corner. `row_end` is how
  /// far south the main street's own rows may run.
  pub(super) fn town_rows(&mut self, plan: &TownPlan, row_end: f64) {
    let blocks = plan.blocks;
    let market = plan.market();
    let north = plan.cross + CROSS_STREET + EAVESDRIP;

    for side in [-1.0, 1.0] {
      let facing = if side > 0.0 {
        Facing::West
      } else {
        Facing::East
      };
      let rows = ladder(plan, side);
      let market_front = market.east + EAVESDRIP;
      // The row whose rear lane the market's own row backs onto.
      let behind = rows
        .iter()
        .position(|&(_, rear)| rear - market_front >= PLOT_LEAST)
        .unwrap_or(rows.len() - 1);
      let link = (behind > 0).then(|| {
        Patch::between(
          (side * market.east, market.south + EAVESDRIP),
          (
            side * (rows.get(behind - 1).map_or(market.east, |row| row.1) + BACK_LANE),
            market.south + EAVESDRIP + BACK_LANE,
          ),
        )
      });
      let south_from = link.map_or(market.south + WAY_BETWEEN, |link| link.south + EAVESDRIP);
      // The smithy stands by the gate, where horses come in: on the side away from
      // the inn's, which has a stable's traffic of its own.
      let by_gate = if side * plan.flip < 0.0 {
        BuildingKind::Smithy
      } else {
        BuildingKind::TownHouse
      };
      let row = |patch: Patch, north_end, south_end| Row {
        lot: Lot::of_patch(&patch, facing),
        kinds: &ROW_HOUSES,
        // A lot's first house is its northmost when it faces west.
        ends: if facing == Facing::West {
          (north_end, south_end)
        } else {
          (south_end, north_end)
        },
        style: plan.style,
        climate: plan.climate,
      };

      if let Some(link) = link {
        self.pave(&link, PAVING.0);
      }

      for (at, &(_, rear)) in rows.iter().enumerate().take(rows.len() - 1) {
        let from = if at < behind {
          market.south + EAVESDRIP
        } else {
          plan.cross + CROSS_STREET
        };

        self.pave(
          &Patch::between(
            (side * rear, from),
            (side * (rear + BACK_LANE), blocks.south),
          ),
          PAVING.0,
        );
      }

      if let Some(&(_, rear)) = rows.get(behind) {
        self.row(&row(
          Patch::between((side * market_front, north), (side * rear, market.south)),
          None,
          None,
        ));
      }

      for (at, &(front, rear)) in rows.iter().enumerate() {
        let corner = Some(BuildingKind::TownHouse);
        let patch = |from: f64, to: f64| Patch::between((side * front, from), (side * rear, to));

        if at == 0 {
          self.row(&row(patch(south_from, row_end), corner, Some(by_gate)));
        } else if at <= behind {
          // A row of the built-up quarter is houses wall to wall from end to end.
          self.row(&row(
            patch(south_from, blocks.south - EAVESDRIP),
            None,
            None,
          ));
        } else {
          self.row(&row(patch(north, blocks.south - EAVESDRIP), corner, None));
        }
      }
    }
  }
}
