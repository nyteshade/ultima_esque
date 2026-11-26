//! The ground as whoever builds on it measures it: heights in metres at places in metres.

use models::{Collider, ColliderShape, Vec3};
use world::{World, WorldError, WorldSampler};

/// How far apart the ground is measured under an outline, in metres, at most: half the
/// 2.5 m between the vertices of the ground's own grid (a 10 m tile of 4 vertices), so
/// no vertex under the outline is farther than 0.9 m from a measured point.
const SAMPLE_STEP: f64 = 1.25;

/// The lowest and the highest ground under an outline, in metres above sea level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundSpan {
  /// The lowest ground.
  pub low: f64,
  /// The highest ground.
  pub high: f64,
}

impl GroundSpan {
  /// How far the ground falls across the outline, in metres.
  #[must_use]
  pub fn fall(&self) -> f64 {
    self.high - self.low
  }
}

/// The ground of one world, measured in metres: x east of the map's west edge and z
/// south of its north edge, heights above mean sea level. Places past the map's edge are
/// the ground of the map's next copy, as the sampler wraps.
pub(super) struct Ground<'world> {
  /// The world's grids.
  sampler: WorldSampler<'world>,
  /// Side of a tile, in metres.
  tile: f64,
  /// Mean sea level, in metres.
  sea: f64,
}

impl<'world> Ground<'world> {
  /// The ground of `world`.
  ///
  /// # Errors
  ///
  /// [`WorldError`] when the world's grids are not the size its manifest says.
  pub(super) fn new(world: &'world World) -> Result<Self, WorldError> {
    Ok(Self {
      sampler: WorldSampler::new(world)?,
      tile: world.manifest.tile_size_meters,
      sea: world.manifest.sea_level * world.manifest.tile_size_meters,
    })
  }

  /// The world's grids, for the rules that ask in tiles.
  pub(super) fn sampler(&self) -> &WorldSampler<'world> {
    &self.sampler
  }

  /// Mean sea level, in metres.
  pub(super) fn sea(&self) -> f64 {
    self.sea
  }

  /// Height of the ground at a place, in metres.
  pub(super) fn height(&self, x: f64, z: f64) -> f64 {
    self.sampler.height_at(x / self.tile, z / self.tile) * self.tile
  }

  /// The lowest and highest ground under an outline, measured every [`SAMPLE_STEP`] at
  /// most, its edge and corners included.
  pub(super) fn span(&self, outline: &Collider) -> GroundSpan {
    let (half_width, half_depth, round) = match outline.shape {
      ColliderShape::Rect {
        half_width,
        half_depth,
      } => (half_width, half_depth, false),
      ColliderShape::Round { radius } => (radius, radius, true),
    };
    let steps = |half: f64| (half * 2.0 / SAMPLE_STEP).ceil().max(1.0);
    let (across, along) = (steps(half_width), steps(half_depth));
    let mut span = GroundSpan {
      low: f64::INFINITY,
      high: f64::NEG_INFINITY,
    };
    let mut column = 0.0;

    while column <= across {
      let mut row = 0.0;

      while row <= along {
        let local = Vec3::new(
          half_width * (column / across * 2.0 - 1.0),
          0.0,
          half_depth * (row / along * 2.0 - 1.0),
        );
        // A circle is measured where its box is, drawn in onto its rim.
        let local = if round && local.length() > half_width {
          local * (half_width / local.length())
        } else {
          local
        };
        let at = local.turned_y(outline.turn);
        let height = self.height(outline.x + at.x, outline.z + at.z);

        span.low = span.low.min(height);
        span.high = span.high.max(height);
        row += 1.0;
      }

      column += 1.0;
    }

    span
  }

  /// How steeply the ground climbs across a place: metres up per metre toward the
  /// place's own +x and per metre toward its own +z, measured between the middles of
  /// the sides of a rectangle `half_width` by `half_depth` turned by `turn`.
  pub(super) fn slopes(
    &self,
    x: f64,
    z: f64,
    turn: f64,
    half_width: f64,
    half_depth: f64,
  ) -> (f64, f64) {
    let rise = |reach: Vec3| {
      let to = reach.turned_y(turn);
      let run = reach.length() * 2.0;

      if run > 0.0 {
        (self.height(x + to.x, z + to.z) - self.height(x - to.x, z - to.z)) / run
      } else {
        0.0
      }
    };

    (
      rise(Vec3::new(half_width, 0.0, 0.0)),
      rise(Vec3::new(0.0, 0.0, half_depth)),
    )
  }
}
