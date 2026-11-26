//! The stone base a building stands on where the ground falls away under it.

use models::{Detail, Mesh, Model, Modelled, Paint, Shading, Surface, Vec3, block, cylinder};

/// Sides round a tower's plinth seen up close: at 3.6 m radius each is 0.7 m long, the
/// length of a large dressed block.
const ROUND_SIDES: usize = 32;

/// How far the plinth's stone wanders in colour from block to block, as a share: rubble
/// is rougher than a curtain wall's dressed stone (0.06).
const STONE_MOTTLE: f64 = 0.1;

/// A plinth: a block of masonry whose top is level with a building's own ground (y = 0)
/// and which goes down to below the lowest ground under the building, so that a house on
/// a slope stands on a terrace instead of in the air. All measures are metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plinth {
  /// Half its size along x; the radius of a round one.
  pub half_width: f64,
  /// Half its size along z.
  pub half_depth: f64,
  /// How far it goes down from its top.
  pub depth: f64,
  /// True under a round tower.
  pub round: bool,
  /// Colour of the stone, as three sRGB bytes.
  pub stone: [u8; 3],
}

impl Modelled for Plinth {
  fn model(&self, detail: Detail) -> Model {
    let stone = Paint::new(self.stone, Surface::Masonry).mottled(STONE_MOTTLE);
    let mut solid = Mesh::new();
    let shape = if self.round {
      cylinder(self.half_width, self.depth, detail.sides(ROUND_SIDES))
    } else {
      block(self.half_width * 2.0, self.depth, self.half_depth * 2.0)
    };

    solid.add(&shape.moved(Vec3::Y * -self.depth), &stone, Shading::Flat);

    Model {
      solid,
      ..Model::new()
    }
  }
}
