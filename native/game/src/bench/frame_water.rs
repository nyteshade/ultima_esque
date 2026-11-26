//! The water of one frame.

use render::SceneWater;
use rules::atmosphere::Conditions;
use rules::water_surface::SurfaceState;
use rules::{ShownBubble, ShownRing};

/// What a frame shows of the water: how long it has been moving, where the tide stands,
/// and the marks a swimmer has left on it. The avatar of the frame was moved through this
/// same sea (`Player::step`), so what floats is drawn in the surface it floated in.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FrameWater {
  /// How long the water has been moving, in seconds: the time the frames before this one
  /// add up to.
  pub seconds: f64,
  /// How far the tide stands above mean sea level, in meters (`rules::tide_height`).
  pub tide_meters: f64,
  /// The rings spreading on the water, in meters as the avatar's place is.
  pub rings: Vec<ShownRing>,
  /// A diver's bubbles, in meters likewise.
  pub bubbles: Vec<ShownBubble>,
}

impl FrameWater {
  /// Water that has been moving for `seconds` with the tide `tide_meters` above mean sea
  /// level and no swimmer in it: what the free camera sees.
  #[must_use]
  pub fn unmarked(seconds: f64, tide_meters: f64) -> Self {
    Self {
      seconds,
      tide_meters,
      rings: Vec::new(),
      bubbles: Vec::new(),
    }
  }

  /// This water as a frame is drawn with it: its tide under it, and the surface as clear
  /// weather leaves it. The weather is clear until phase 6 draws the others, so no rain
  /// roughens the surface and no wind breaks it white.
  ///
  /// This is the one place the three ways of drawing a frame (the window, a screenshot and
  /// a bench) get their water from, so the same tide and time give the same sea in each.
  #[must_use]
  pub fn drawn(&self) -> SceneWater<'_> {
    SceneWater {
      seconds: self.seconds,
      tide_meters: self.tide_meters,
      // It is not raining in clear weather.
      surface: SurfaceState::under(0.0, Conditions::CLEAR.wind),
      rings: &self.rings,
      bubbles: &self.bubbles,
    }
  }
}
