//! Where a window's glass is, and which way it faces: what a lit window's light is hung
//! on out in the street.

use crate::math::Vec3;

use super::building_plan::BuildingPlan;
use super::opening::{Fill, Opening};

/// A window's glass, as the street sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowGlass {
  /// The middle of the glass, in the building's own space, in metres.
  pub middle: Vec3,
  /// The way the glass faces, out of the building, one metre long.
  pub outward: Vec3,
  /// How wide the window is, in metres.
  pub width: f64,
  /// How far the wall's outside face stands out from the origin of the opening's frame, in
  /// metres (`opening_reach`'s second figure): the glass is set this far in from it.
  pub face: f64,
}

impl BuildingPlan {
  /// The glass of `opening`, if it is a glazed window in an outside wall: where its middle
  /// is in the building's own space, which way it faces, and how wide it is. `None` for a
  /// door, an arch, a bare slit, or a window between two rooms, which no street sees.
  #[must_use]
  pub fn window_glass(&self, opening: &Opening) -> Option<WindowGlass> {
    let Fill::Window(fill) = opening.fill else {
      return None;
    };

    if !fill.glazed || !self.is_outside(opening) {
      return None;
    }

    let frame = self.opening_frame(opening)?;
    // The glass stands in the frame's own plane, `glass_plane` out from its origin, and
    // reaches from the sill to the head: its middle is half the window's height up.
    let middle =
      frame.origin + frame.z * self.glass_plane(opening) + frame.y * (opening.height / 2.0);

    Some(WindowGlass {
      middle,
      outward: frame.z,
      width: opening.width,
      face: self.opening_reach(opening).1,
    })
  }
}
