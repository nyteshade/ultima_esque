//! The corners of one clump that every instance of ground cover is a copy of.

/// Numbers that place one corner: east, up, south. Same value as `NUMBERS_PER_CORNER` in
/// blade-clump-shape.js.
pub const NUMBERS_PER_CORNER: usize = 3;

/// One clump of blades or stand of flowers, as triangles: what `bladeClumpShape` and
/// `flowerClumpShape` give.
#[derive(Debug, Clone, PartialEq)]
pub struct ClumpShape {
  /// Three numbers a corner: meters east, up and south of the clump's root. Every three
  /// corners are one triangle, and each triangle is given once facing each way.
  pub positions: Vec<f64>,
  /// Three numbers a corner: how light it is, as red, green and blue, which the clump's
  /// tint is multiplied by.
  pub colors: Vec<f64>,
}

impl ClumpShape {
  /// A shape with no corners yet.
  pub(super) fn new() -> Self {
    Self {
      positions: Vec::new(),
      colors: Vec::new(),
    }
  }

  /// Adds one corner at `place` (meters east, up and south), as light as `light`.
  pub(super) fn corner(&mut self, place: [f64; NUMBERS_PER_CORNER], light: f64) {
    self.positions.extend(place);
    self.colors.extend([light; NUMBERS_PER_CORNER]);
  }
}
