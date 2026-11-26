//! The level of detail a thing is drawn with.

use super::view_scale::ViewScale;

/// Chooses a level of detail, level 0 being the finest, so that what a coarser level gets
/// wrong stays under a given size on screen, and so that a thing near the line between two
/// levels does not flicker from one to the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DetailChooser {
  /// The largest a level's error may be on screen, in pixels.
  allowed_pixels: f64,
}

impl DetailChooser {
  /// The share of the allowed error a coarser level must be under before a thing is moved
  /// to it from a finer one. A thing leaves a level for a finer one at the allowed error
  /// and goes back only at four fifths of it, which is a quarter further away: the avatar's
  /// camera glides and bobs by a few percent of its distance, far less than that, so
  /// nothing changes level twice without the camera having truly moved.
  pub const COARSER_ONLY_UNDER: f64 = 0.8;

  /// A chooser that lets a level's error be `allowed_pixels` on screen.
  #[must_use]
  pub fn new(allowed_pixels: f64) -> Self {
    Self { allowed_pixels }
  }

  /// The level to draw with, given what each coarser level gets wrong.
  ///
  /// `errors_meters[k]` is the furthest level `k + 1` strays from level 0, in meters; the
  /// errors must not shrink from one level to the next. `distance_meters` is how far the
  /// nearest part of the thing is, `scale` the view, and `previous` the level it was last
  /// drawn with, if it was drawn. The answer is the coarsest level whose error is within
  /// what is allowed: a level coarser than `previous` must be under
  /// [`DetailChooser::COARSER_ONLY_UNDER`] of it.
  #[must_use]
  pub fn by_error(
    &self,
    errors_meters: &[f64],
    distance_meters: f64,
    scale: &ViewScale,
    previous: Option<usize>,
  ) -> usize {
    errors_meters
      .iter()
      .enumerate()
      .take_while(|(index, error)| {
        let level = index + 1;
        let allowed = if previous.is_some_and(|previous| level > previous) {
          self.allowed_pixels * Self::COARSER_ONLY_UNDER
        } else {
          self.allowed_pixels
        };

        scale.pixels(**error, distance_meters) <= allowed
      })
      .count()
  }

  /// The level to draw a thing `size_meters` across with, given the size on screen below
  /// which each coarser level will do: `begins_below_pixels[k]` is where level `k + 1`
  /// begins, and the sizes must shrink from one level to the next. Held steady in the same
  /// way: a level coarser than `previous` begins at [`DetailChooser::COARSER_ONLY_UNDER`]
  /// of its size. The chooser's own allowed error plays no part.
  #[must_use]
  pub fn by_size(
    size_meters: f64,
    distance_meters: f64,
    scale: &ViewScale,
    begins_below_pixels: &[f64],
    previous: Option<usize>,
  ) -> usize {
    let size = scale.pixels(size_meters, distance_meters);

    begins_below_pixels
      .iter()
      .enumerate()
      .take_while(|(index, begins)| {
        let level = index + 1;
        let begins = if previous.is_some_and(|previous| level > previous) {
          **begins * Self::COARSER_ONLY_UNDER
        } else {
          **begins
        };

        size < begins
      })
      .count()
  }
}
