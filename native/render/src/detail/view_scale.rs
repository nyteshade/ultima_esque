//! How many pixels a length covers at a distance.

/// Halves of a field of view either side of the line of sight.
const HALVES: f64 = 2.0;

/// The scale of one view: a picture so many pixels high, seen through a field of view of
/// so many radians from top to bottom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewScale {
  /// How many pixels a length of one meter covers, one meter ahead of the camera, at the
  /// middle of the picture: `height / (2 tan(field of view / 2))`.
  pixels_per_meter_at_one_meter: f64,
}

impl ViewScale {
  /// The scale of a picture `height_pixels` high seen through `field_of_view_radians` from
  /// top to bottom.
  #[must_use]
  pub fn new(height_pixels: f64, field_of_view_radians: f64) -> Self {
    Self {
      pixels_per_meter_at_one_meter: height_pixels
        / (HALVES * (field_of_view_radians / HALVES).tan()),
    }
  }

  /// How many pixels a length of `meters` across the line of sight covers at
  /// `distance_meters`. Nearer than a millimeter counts as a millimeter, so that what the
  /// camera stands in is very large, not infinite.
  #[must_use]
  pub fn pixels(&self, meters: f64, distance_meters: f64) -> f64 {
    /// The nearest a distance is taken to be, in meters.
    const NEAREST_METERS: f64 = 0.001;

    meters * self.pixels_per_meter_at_one_meter / distance_meters.max(NEAREST_METERS)
  }
}
