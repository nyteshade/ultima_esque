//! The water at one moment.

use rules::water_surface::SurfaceState;
use rules::{ShownBubble, ShownRing};

/// The sea and the rivers as one frame shows them. The rules that answer each part are in
/// `rules`; whoever asks for a frame gathers them here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneWater<'frame> {
  /// How long the water has been moving, in seconds: the swell, the small waves, the
  /// lapping at the shore and the light on the seabed are all where this puts them. Any
  /// length of time; each pattern's phase is brought within one turn before it is narrowed
  /// for the GPU.
  pub seconds: f64,
  /// How far the tide stands above mean sea level, in meters (`rules::tide_height`).
  pub tide_meters: f64,
  /// What the weather does to the surface.
  pub surface: SurfaceState,
  /// The rings spreading on the water, in meters east and south as the avatar's place is:
  /// they need not be wrapped onto the map. A ring with no glow is not drawn.
  pub rings: &'frame [ShownRing],
  /// A diver's bubbles, in meters likewise. A bubble with no radius is not drawn.
  pub bubbles: &'frame [ShownBubble],
}
