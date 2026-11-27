//! How far the ground is drawn, and how much of it from whole chunks.

use rules::CameraRig;
use rules::atmosphere::Conditions;
use rules::fog::Fog;
use world::Manifest;

use super::chunk_grid::ChunkGrid;

/// The narrowest picture the whole chunks are kept for, as its width over its height: one as
/// wide as it is tall. A screen, a window and a picture file are wider than they are tall,
/// and a wider picture brings the widest zoom's camera nearer (`CameraRig::widest_distance`),
/// so its haze ends nearer too. A narrower picture still sees all its ground: the horizon
/// draws whatever lies beyond the whole chunks.
const NARROWEST_KEPT_ASPECT: f64 = 1.0;

/// How far the ground is drawn round the camera, and how far of it is drawn from whole
/// chunks with what stands on them, both in meters.
///
/// The eye sees nothing beyond where the haze is complete (`rules::fog::Fog::far_meters`),
/// so no ground is drawn beyond it: each frame's reach is that frame's haze. Within
/// [`GroundReach::whole_meters`] the ground is drawn from whole chunks, at the level of
/// detail their distance asks for, with everything that stands on them; beyond it, out to
/// the haze, from the horizon: the whole map at the coarsest level, which costs a few
/// megabytes and is always there, so ground still being built never leaves a hole.
///
/// The whole chunks reach as far as the haze ever lets the camera that follows the avatar
/// see: the clearest air, from the widest zoom, in a picture no narrower than
/// [`NARROWEST_KEPT_ASPECT`]. That bounds how many chunks are ever built at once
/// ([`GroundReach::chunk_budget`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundReach {
  /// The furthest whole chunks are drawn, in meters.
  whole_meters: f64,
  /// The furthest any ground is drawn, in meters: where the nearest copy of a chunk stops
  /// being the right one to draw (`ChunkGrid::copy_reach_tiles`).
  farthest_meters: f64,
}

impl GroundReach {
  /// The reach of the ground of a world cut as `grid` describes `manifest`.
  #[must_use]
  pub fn of(manifest: &Manifest, grid: &ChunkGrid) -> Self {
    let tile = grid.tile_meters();
    let map_width = f64::from(manifest.width_tiles) * tile;
    let widest = CameraRig::widest_distance(manifest, NARROWEST_KEPT_ASPECT);
    let clearest = Fog::outdoors(widest, Conditions::CLEAR.visibility, 0.0, 0.0, map_width);
    let farthest_meters = grid.copy_reach_tiles() * tile;

    Self {
      whole_meters: clearest.far_meters.min(farthest_meters),
      farthest_meters,
    }
  }

  /// The furthest whole chunks are ever drawn, in meters.
  #[must_use]
  pub fn whole_meters(&self) -> f64 {
    self.whole_meters
  }

  /// The furthest any ground is ever drawn, in meters.
  #[must_use]
  pub fn farthest_meters(&self) -> f64 {
    self.farthest_meters
  }

  /// How far whole chunks and how far the horizon are drawn this frame, in meters, when the
  /// haze is complete `haze_far_meters` from the eye. A haze that is not a number draws
  /// the whole chunks' reach and no horizon.
  #[must_use]
  pub fn this_frame(&self, haze_far_meters: f64) -> (f64, f64) {
    let haze = if haze_far_meters.is_nan() {
      self.whole_meters
    } else {
      haze_far_meters.max(0.0)
    };

    (haze.min(self.whole_meters), haze.min(self.farthest_meters))
  }

  /// How many built chunks are kept before the furthest are let go: as many as the whole
  /// chunks' reach can hold at once (`ChunkGrid::most_in_view`).
  #[must_use]
  pub fn chunk_budget(&self, grid: &ChunkGrid) -> usize {
    grid.most_in_view(self.whole_meters / grid.tile_meters())
  }
}
