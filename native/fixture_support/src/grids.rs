//! The grids of a small made-up world that a fixture carries.

use crate::{Fixture, JsValue};
use world::{GridAxis, WorldSampler};

/// The made-up world's grids, read out of the fixture.
pub struct Grids {
  /// Grid width, in vertices.
  pub vertex_width: u32,
  /// Grid height, in vertices.
  pub vertex_height: u32,
  /// Grid vertices along one side of a tile.
  pub vertices_per_tile: u32,
  /// Ground height per vertex.
  pub heights: Vec<f32>,
  /// Blocked value per vertex.
  pub blocked: Vec<u8>,
  /// Speed class per vertex.
  pub speed: Vec<u8>,
  /// Four terrain indices per vertex.
  pub material_ids: Vec<u8>,
}

#[expect(
  clippy::unwrap_used,
  clippy::missing_panics_doc,
  reason = "a helper only tests call: a panic here is the test failing, as it is in tests/"
)]
impl Grids {
  /// Reads the `world` entry of the fixture.
  pub fn from_fixture(fixture: &Fixture) -> Self {
    Self::from_entry(&fixture.extra("world"))
  }

  /// Reads grids out of an entry of a fixture: the one named `world`, or another world
  /// the fixture carries beside it.
  pub fn from_entry(world: &JsValue) -> Self {
    let bytes = |name: &str| world.field(name).list().iter().map(JsValue::byte).collect();

    Self {
      vertex_width: world.field("vertexWidth").count(),
      vertex_height: world.field("vertexHeight").count(),
      vertices_per_tile: world.field("verticesPerTile").count(),
      heights: world
        .field("heights")
        .list()
        .iter()
        .map(JsValue::float32)
        .collect(),
      blocked: bytes("blocked"),
      speed: bytes("speed"),
      material_ids: bytes("materialIds"),
    }
  }

  /// The sampler over these grids, for a world that wraps on both axes, as every made-up
  /// world but the oblong one does.
  pub fn sampler(&self) -> WorldSampler<'_> {
    self.sampler_wrapping(true, true)
  }

  /// The sampler over these grids, for a world whose axes wrap or stop as given.
  pub fn sampler_wrapping(&self, wraps_x: bool, wraps_y: bool) -> WorldSampler<'_> {
    WorldSampler::from_grids(
      GridAxis {
        size: self.vertex_width,
        wraps: wraps_x,
      },
      GridAxis {
        size: self.vertex_height,
        wraps: wraps_y,
      },
      self.vertices_per_tile,
      &self.heights,
      &self.blocked,
      &self.speed,
      &self.material_ids,
    )
    .unwrap()
  }
}
