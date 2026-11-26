//! The outline of a building on the ground.

/// The outline of a building's outside walls on the ground, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Footprint {
  /// A rectangle: `width` east to west, `depth` north to south, over the outside faces
  /// of the walls.
  Rect {
    /// Size along x.
    width: f64,
    /// Size along z.
    depth: f64,
  },
  /// A circle, for a tower that may taper: `radius` to the outside face at the ground
  /// and `top_radius` at the top of the wall.
  Round {
    /// Outside radius at the ground.
    radius: f64,
    /// Outside radius at the top of the wall.
    top_radius: f64,
  },
}

impl Footprint {
  /// Half the building's size along x and along z at the ground, over the outside of
  /// the walls.
  #[must_use]
  pub fn half_extent(&self) -> (f64, f64) {
    match *self {
      Self::Rect { width, depth } => (width / 2.0, depth / 2.0),
      Self::Round { radius, .. } => (radius, radius),
    }
  }

  /// True for a round tower.
  #[must_use]
  pub fn is_round(&self) -> bool {
    matches!(self, Self::Round { .. })
  }
}
