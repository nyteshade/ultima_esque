//! A built chunk where it stands this frame.

/// One built chunk within the view distance, at its copy nearest the camera. Its place in
/// the renderer's list is also its place in the instance buffer of chunk offsets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PlacedChunk {
  /// Its position in the chunk cache.
  pub(crate) position: usize,
  /// How far east of the camera its north-west corner is, in meters.
  pub(crate) east_meters: f64,
  /// How far south of the camera its north-west corner is, in meters.
  pub(crate) south_meters: f64,
  /// Height of its lowest vertex, in meters above sea level.
  pub(crate) lowest_meters: f64,
  /// Height of its highest vertex, in meters above sea level.
  pub(crate) highest_meters: f64,
}

impl PlacedChunk {
  /// The corners of the box that holds the chunk, for asking a view whether it sees it:
  /// the lowest and the highest, each as east, up and south. `side_meters` is the length
  /// of a chunk's side.
  pub(crate) fn corners(&self, side_meters: f64) -> ([f64; 3], [f64; 3]) {
    (
      [self.east_meters, self.lowest_meters, self.south_meters],
      [
        self.east_meters + side_meters,
        self.highest_meters,
        self.south_meters + side_meters,
      ],
    )
  }
}
