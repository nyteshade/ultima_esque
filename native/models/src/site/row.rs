//! A row of houses along a street, each on its own plot.

use rules::interiors::climate::Climate;

use crate::building::{
  BuildingKind, BuildingPlan, BuildingStyle, Footprint, RoomUse, WallRef, WallSide, house_way,
};
use crate::number::{real, whole};

use super::boundary::FENCE;
use super::lot::Lot;
use super::site::SiteThing;
use super::site_builder::{OFF_STREET, SiteBuilder, WAY_BETWEEN};

/// The least and greatest width of an alley left through a row where its houses do
/// not fill their street's length, in metres: a walker's 0.84 m and elbow room, up to
/// a way a handcart goes down. The twittens and ginnels of English towns and the
/// andrones of the bastides are 1 to 2.5 m.
const ALLEY: (f64, f64) = (1.2, 2.4);

/// Width of the gap left in a plot's back fence for its gate, in metres: a walker and
/// a barrow.
const GATE_GAP: f64 = 1.2;

/// The least depth of ground behind a house that is fenced as a yard, in metres: the
/// ground kept before the back door (2.5 m) and a fence's width. Less than that is a
/// doorstep on the lane.
const YARD_LEAST: f64 = 3.6;

/// How many houses are drawn up, at most, to find one narrow enough for what is left
/// of a row's length.
const FILL_TRIES: usize = 4;

/// A row of houses to lay along the front of a lot: each on a plot as wide as itself
/// that runs back the lot's whole depth, its yard closed by fences from its neighbours
/// and from the lane behind, with a gate's gap in the back fence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Row {
  /// The ground: its front is the street's side, its back a lane's.
  pub(super) lot: Lot,
  /// What the plots between the two end ones are built with, one picked for each.
  pub(super) kinds: &'static [BuildingKind],
  /// What the first and the last plot are built with, where that is not one of
  /// `kinds`: a house with windows in its side on a corner, a workshop.
  pub(super) ends: (Option<BuildingKind>, Option<BuildingKind>),
  /// The way the settlement builds.
  pub(super) style: BuildingStyle,
  /// The country it stands in.
  pub(super) climate: Climate,
}

/// How many ways of building are drawn up, at most, to find a house a shade of its
/// settlement's own: with three ways to draw from, eight draws miss one of them less
/// than one time in twenty.
const STYLE_TRIES: usize = 8;

/// How far a house's roof may be from its settlement's in colour and still be of the
/// same roofing, as the sum of the differences of the three sRGB bytes: the shades of
/// one roofing (tile, slate, thatch) lie within 45 of each other, and two roofings
/// more than 130 apart.
const SAME_ROOFING: u32 = 80;

/// How far from the end of a shop's front its sign hangs, in metres: a board's width
/// clear of the neighbour's wall.
const SIGN_FROM_END: f64 = 0.7;

/// The colours shop signs are painted in, as (board, device): dark green with gilt,
/// oxblood with cream, blue with white, black with gilt.
const SIGNS: [([u8; 3], [u8; 3]); 4] = [
  ([0x2f, 0x4a, 0x38], [0xd8, 0xb0, 0x40]),
  ([0x6a, 0x24, 0x22], [0xe6, 0xdc, 0xc0]),
  ([0x2c, 0x40, 0x66], [0xf0, 0xf0, 0xea]),
  ([0x1e, 0x1c, 0x1a], [0xd8, 0xb0, 0x40]),
];

/// One house of a row as drawn up, before it is stood.
struct Drawn {
  /// Its plan.
  plan: Box<BuildingPlan>,
  /// Its size along the street, in metres.
  width: f64,
  /// Its size back from the street.
  depth: f64,
  /// The gap left between it and the house before it.
  gap: f64,
}

/// One house of a row where it stands: the plot it is on.
struct Plot {
  /// Where the house begins along the row, in metres.
  from: f64,
  /// Where it ends.
  to: f64,
  /// Its size back from the street.
  depth: f64,
  /// The gap left between it and the house before it.
  gap: f64,
  /// True when the gate in the plot's back fence is at its high end along the row:
  /// the end the house's back door is nearer, so the way from one to the other runs
  /// straight up one side of the yard.
  gate_high: bool,
}

/// The gap left between two neighbouring houses of a row, in metres: none between two
/// built to share a wall, and otherwise a way between.
fn gap_between(before: BuildingKind, after: BuildingKind) -> f64 {
  if before == BuildingKind::RowHouse && after == BuildingKind::RowHouse {
    0.0
  } else {
    WAY_BETWEEN
  }
}

impl SiteBuilder {
  /// The way one house of a settlement is built: the settlement's roofing in a shade of
  /// its own, under walls built one of the ways its country builds ([`house_way`]),
  /// picked for its plot. A settlement is built of what is to hand, one clay and one
  /// quarry, so a house's roof shade is looked for among those of the settlement's own
  /// way of building, and is the settlement's own where none is found.
  pub(super) fn house_style(&mut self, style: &BuildingStyle, climate: Climate) -> BuildingStyle {
    let mut shade = *style;

    for _ in 0..STYLE_TRIES {
      let own = BuildingStyle::of_climate(climate, self.building_seed());
      let apart: u32 = own
        .roof
        .iter()
        .zip(&style.roof)
        .map(|(mine, theirs)| u32::from(mine.abs_diff(*theirs)))
        .sum();

      if own.build == style.build && own.cover == style.cover && apart <= SAME_ROOFING {
        shade = own;

        break;
      }
    }

    house_way(&shade, climate, self.building_seed())
  }

  /// Draws up one house for a row. `None` for a kind that is not rectangular.
  fn draw(&mut self, kind: BuildingKind, row: &Row, gap: f64) -> Option<Drawn> {
    let style = self.house_style(&row.style, row.climate);
    let SiteThing::Building(plan) = self.plan(kind, &style) else {
      return None;
    };
    let Footprint::Rect { width, depth } = plan.footprint else {
      return None;
    };

    // A house must leave the half metre its back wall keeps off the lane behind.
    (depth + OFF_STREET <= row.lot.depth).then_some(Drawn {
      plan,
      width,
      depth,
      gap,
    })
  }

  /// Draws up the houses of a row: the end ones, and between them as many as fit.
  fn draw_row(&mut self, row: &Row) -> Vec<Drawn> {
    let length = row.lot.width;
    let first = row.ends.0.and_then(|kind| self.draw(kind, row, 0.0));
    let last = row.ends.1.and_then(|kind| self.draw(kind, row, 0.0));
    let mut drawn: Vec<Drawn> = first
      .into_iter()
      .filter(|house| house.width <= length)
      .collect();
    let mut used: f64 = drawn.iter().map(|house| house.width).sum();
    let fallback = row.kinds.first().copied().unwrap_or(BuildingKind::RowHouse);
    let mut tries = 0;

    while tries < FILL_TRIES {
      let kind = self.pick(row.kinds, fallback);
      let gap = drawn
        .last()
        .map_or(0.0, |before| gap_between(before.plan.kind, kind));
      let after = last
        .as_ref()
        .map_or(0.0, |end| end.width + gap_between(kind, end.plan.kind));

      match self.draw(kind, row, gap) {
        Some(house) if used + gap + house.width + after <= length => {
          used += gap + house.width;
          drawn.push(house);
          tries = 0;
        }
        _ => tries += 1,
      }
    }

    if let Some(mut end) = last {
      end.gap = drawn
        .last()
        .map_or(0.0, |before| gap_between(before.plan.kind, end.plan.kind));

      if used + end.gap + end.width <= length {
        drawn.push(end);
      }
    }

    drawn
  }

  /// Closes the yard behind each house of a row with fences and fills it. A plot's
  /// side fence stands on the line it shares with a house built against its
  /// neighbour's; where a way is left between two houses it runs along the further
  /// house's wall, so the way leads into the nearer one's yard; and an alley through
  /// the row has a fence on each side and is kept clear to the lane behind.
  fn close_plots(&mut self, row: &Row, plots: &[Plot]) {
    let lot = row.lot;
    let rear = lot.depth - FENCE;

    // On plots too short for a yard the houses' back doors open on the lane itself.
    if plots.iter().all(|plot| lot.depth - plot.depth < YARD_LEAST) {
      return;
    }

    for (at, plot) in plots.iter().enumerate() {
      let after = plots.get(at + 1);
      let yard_from = if at == 0 || plot.gap >= ALLEY.0 {
        self.fence_back(&lot, plot.from + FENCE / 2.0, plot.depth, rear);
        plot.from + FENCE
      } else if plot.gap > 0.0 {
        plot.from
      } else {
        plot.from + FENCE / 2.0
      };
      let yard_to = match after {
        Some(next) if next.gap >= ALLEY.0 => {
          self.keep_clear(lot.part((plot.to, next.from), (0.0, lot.depth)).patch());
          self.fence_back(&lot, plot.to - FENCE / 2.0, plot.depth, rear);
          plot.to - FENCE
        }
        Some(next) if next.gap > 0.0 => {
          self.fence_back(&lot, next.from - FENCE / 2.0, next.depth, rear);
          next.from - FENCE
        }
        Some(next) => {
          self.fence_back(&lot, plot.to, plot.depth.max(next.depth), rear);
          plot.to - FENCE / 2.0
        }
        None => {
          self.fence_back(&lot, plot.to - FENCE / 2.0, plot.depth, rear);
          plot.to - FENCE
        }
      };
      let (fence_from, fence_to) = if plot.gate_high {
        (yard_from, yard_to - GATE_GAP)
      } else {
        (yard_from + GATE_GAP, yard_to)
      };

      self.fence_along(&lot, lot.depth - FENCE / 2.0, fence_from, fence_to);
      self.backyard(
        &lot.part((yard_from, yard_to), (plot.depth, rear)),
        plot.gate_high,
        row.climate,
      );
    }
  }

  /// Lays a row of houses along the front of its lot and closes and fills the yard
  /// behind each. Where the houses do not fill the length an alley is left through the
  /// row. Returns how many houses stand.
  pub(super) fn row(&mut self, row: &Row) -> usize {
    let lot = row.lot;
    let mut drawn = self.draw_row(row);
    let used: f64 = drawn.iter().map(|house| house.gap + house.width).sum();
    let slack = (lot.width - used).max(0.0);

    // What the houses leave over is an alley through the row, if it is wide enough
    // for one, and otherwise ground at the row's two ends.
    if drawn.len() >= 2 {
      let at = 1 + whole(self.roll() * real(drawn.len() - 1)).min(drawn.len() - 2);

      if let Some(house) = drawn.get_mut(at)
        && house.gap + slack >= ALLEY.0
      {
        house.gap = (house.gap + slack).min(ALLEY.1);
      }
    }

    let used: f64 = drawn.iter().map(|house| house.gap + house.width).sum();
    let mut along = ((lot.width - used) / 2.0).max(0.0);
    let mut stood = 0;
    let mut plots: Vec<Plot> = Vec::new();

    for house in drawn {
      let (from, to) = (along + house.gap, along + house.gap + house.width);
      let (x, z) = lot.at(f64::midpoint(from, to), house.depth / 2.0);
      let back_door = house.plan.entrances().find_map(|door| match door.wall {
        WallRef::Outer(WallSide::North) => Some(door.along),
        _ => None,
      });

      plots.push(Plot {
        from,
        to,
        depth: house.depth,
        gap: house.gap,
        gate_high: back_door.is_none_or(|door| door >= 0.0),
      });

      // A house that keeps a shop hangs out its sign at the end of its front away
      // from its door, clear of the ground before it.
      let keeps_shop = house
        .plan
        .rooms
        .iter()
        .any(|room| room.purpose == RoomUse::Shop);
      let door = house.plan.entrances().next().map_or(0.0, |door| door.along);
      let sign_along =
        f64::midpoint(from, to) - door.signum() * (house.width / 2.0 - SIGN_FROM_END);

      if self.stand(SiteThing::Building(house.plan), x, z, lot.turn()) {
        stood += 1;

        if keeps_shop {
          let colours = self.pick(&SIGNS, SIGNS[0]);

          self.sign(&lot, sign_along, 0.0, colours);
        }
      }

      along = to;
    }

    self.close_plots(row, &plots);
    stood
  }
}
