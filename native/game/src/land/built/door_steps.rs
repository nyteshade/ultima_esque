//! The flight of steps from a door down to ground that lies below the building's floor.

use models::{
  DOOR_APPROACH, Detail, Mesh, Model, Modelled, Paint, STEP_GOING, STEP_RISE, Shading, Surface,
  Vec3, cuboid,
};

/// How far the flight's masonry goes below its lowest tread, in metres: the ground it
/// lands on is measured at the foot of the flight, and may fall a little more across the
/// flight's width.
const STEPS_FOOTING: f64 = 0.6;

/// How far the steps' stone wanders in colour, as a share: worn dressed stone, as a
/// curtain wall's (0.06).
const STONE_MOTTLE: f64 = 0.06;

/// A flight of stone steps outside a door. Its origin is the foot of the wall under the
/// middle of the doorway, at the building's own ground (y = 0); a landing as deep as the
/// place someone stands before going in (`models::DOOR_APPROACH`) runs out to the south
/// (+z), and from its edge `steps` steps go down, each `models::STEP_RISE` lower and
/// `models::STEP_GOING` deep. All measures are metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorSteps {
  /// Width of the flight along x.
  pub width: f64,
  /// How many steps go down from the landing.
  pub steps: u32,
  /// Colour of the stone, as three sRGB bytes.
  pub stone: [u8; 3],
}

impl DoorSteps {
  /// How far below the landing the flight's foot is, in metres.
  #[must_use]
  pub fn drop(&self) -> f64 {
    f64::from(self.steps) * STEP_RISE
  }

  /// How far out from the wall the flight's foot is, in metres.
  #[must_use]
  pub fn reach(&self) -> f64 {
    DOOR_APPROACH + f64::from(self.steps) * STEP_GOING
  }
}

impl Modelled for DoorSteps {
  fn model(&self, _detail: Detail) -> Model {
    let stone = Paint::new(self.stone, Surface::Stone).mottled(STONE_MOTTLE);
    let mut solid = Mesh::new();
    let half = self.width / 2.0;
    let bottom = -self.drop() - STEPS_FOOTING;

    solid.add(
      &cuboid(
        Vec3::new(-half, bottom, 0.0),
        Vec3::new(half, 0.0, DOOR_APPROACH),
      ),
      &stone,
      Shading::Flat,
    );

    for step in 1..=self.steps {
      let top = -f64::from(step) * STEP_RISE;
      let from = DOOR_APPROACH + f64::from(step - 1) * STEP_GOING;

      solid.add(
        &cuboid(
          Vec3::new(-half, bottom, from),
          Vec3::new(half, top, from + STEP_GOING),
        ),
        &stone,
        Shading::Flat,
      );
    }

    Model {
      solid,
      ..Model::new()
    }
  }
}
