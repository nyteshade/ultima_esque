//! What one frame of a bench shows.

use render::{Camera, FigurePlacement};

use super::frame_water::FrameWater;
use crate::gates::GateFrame;

/// The avatar a camera follows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Followed {
  /// Where the avatar is, in tiles east of the map's west edge.
  pub x_tiles: f64,
  /// Where it is, in tiles south of the map's north edge.
  pub y_tiles: f64,
  /// How high it is, in meters above sea level.
  pub altitude_meters: f64,
  /// How far behind it the camera is, in meters.
  pub distance_meters: f64,
  /// Whether it is in a room of a building, with the camera held inside with it: under a
  /// roof, where no rain falls and the sky is out of sight.
  pub indoors: bool,
}

/// The view of one frame: where the picture is taken from, the avatar when there is one,
/// and the water as it is by then.
#[derive(Debug, Clone, PartialEq)]
pub struct BenchFrame {
  /// Where the picture is taken from. Not wrapped onto the map.
  pub camera: Camera,
  /// The avatar to draw. `None` on a flight and through the avatar's own eyes.
  pub figure: Option<FigurePlacement>,
  /// The avatar the camera follows, whether or not it is drawn. `None` for the free camera,
  /// which looks for itself: the weather is then the weather where the camera is.
  pub follows: Option<Followed>,
  /// How long the water has been moving, and what a swimmer has left on it.
  pub water: FrameWater,
  /// What the frame shows of a crossing between gates: the fade and the HUD's line. The
  /// default where no avatar walks.
  pub gate: GateFrame,
}
