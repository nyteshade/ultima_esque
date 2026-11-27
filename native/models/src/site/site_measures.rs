//! What can be measured of a settlement's layout without building it.

use crate::building::{BuildingKind, Footprint};

use super::site::{Site, SiteThing};

impl Site {
  /// The ground inside the settlement's wall, in square metres: inside the inner faces
  /// of its outermost wall, or its whole extent where it has none.
  #[must_use]
  pub fn enclosed_area(&self) -> f64 {
    self
      .parts
      .iter()
      .find_map(|part| match &part.thing {
        SiteThing::Wall(wall) => {
          Some((wall.half_width - wall.thickness) * (wall.half_depth - wall.thickness) * 4.0)
        }
        _ => None,
      })
      .unwrap_or(self.width * self.depth)
  }

  /// The ground under the settlement's roofs, in square metres: the outline over its
  /// walls of every building but the towers and gatehouses of its defences.
  #[must_use]
  pub fn roofed_area(&self) -> f64 {
    self
      .buildings()
      .filter(|(plan, _)| !matches!(plan.kind, BuildingKind::WallTower | BuildingKind::Gatehouse))
      .map(|(plan, _)| match plan.footprint {
        Footprint::Rect { width, depth } => width * depth,
        Footprint::Round { radius, .. } => std::f64::consts::PI * radius * radius,
      })
      .sum()
  }

  /// The share of the ground inside the wall that is under roofs, 0–1: how densely the
  /// settlement is built.
  #[must_use]
  pub fn roofed_share(&self) -> f64 {
    self.roofed_area() / self.enclosed_area()
  }

  /// How many of the settlement's buildings are homes: its cottages, its town houses
  /// and its row houses.
  #[must_use]
  pub fn dwellings(&self) -> usize {
    self
      .buildings()
      .filter(|(plan, _)| {
        matches!(
          plan.kind,
          BuildingKind::Cottage | BuildingKind::TownHouse | BuildingKind::RowHouse
        )
      })
      .count()
  }
}
