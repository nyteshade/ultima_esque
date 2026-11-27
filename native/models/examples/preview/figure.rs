//! The figure stood in a picture to judge scale by.

use models::{Mesh, Paint, Shading, Surface, Vec3, ball, capsule};

/// Height of the avatar, in metres: the figure stood beside a model to judge scale by.
pub(crate) const FIGURE_HEIGHT: f64 = 1.75;

/// Height of the avatar's eyes, in metres: a head's half-height (0.117 m at seven and a
/// half heads to the body) below the crown.
pub(crate) const EYE_HEIGHT: f64 = 1.63;

/// Colour of the figure: a magenta no model is painted in, so it is never taken for part
/// of one.
const FIGURE_COLOR: [u8; 3] = [0x9a, 0x3a, 0x9a];

/// Radius of the head, in metres: a head is a seven-and-a-halfth of the height tall.
const HEAD_RADIUS: f64 = FIGURE_HEIGHT / 7.5 / 2.0;

/// Height of the crotch, in metres: the legs are 47% of a standing adult's height.
const LEG_LENGTH: f64 = FIGURE_HEIGHT * 0.47;

/// Radius of a leg, in metres: a thigh is about 17 cm across.
const LEG_RADIUS: f64 = 0.085;

/// Half the width of the shoulders, in metres: the avatar's collision radius is 0.42 m
/// across the whole figure; the shoulders themselves are 0.44 m wide.
const HALF_SHOULDERS: f64 = 0.22;

/// Radius of the trunk, in metres: a chest about 30 cm deep and wide.
const TRUNK_RADIUS: f64 = 0.15;

/// Radius of an arm, in metres.
const ARM_RADIUS: f64 = 0.05;

/// Length of an arm from the shoulder to the fingertips, in metres: 44% of the height.
const ARM_LENGTH: f64 = FIGURE_HEIGHT * 0.44;

/// Sides round each limb.
const SIDES: usize = 12;

/// Rings in each rounded end.
const RINGS: usize = 4;

/// A standing figure 1.75 m tall with its feet at (`x`, 0, `z`): legs, trunk, arms and
/// head in the proportions of an adult, plain enough not to be taken for a model.
pub(crate) fn figure(x: f64, z: f64) -> Mesh {
  let mut mesh = Mesh::new();
  let paint = Paint::new(FIGURE_COLOR, Surface::Plain);
  let shoulder = FIGURE_HEIGHT - 2.0 * HEAD_RADIUS - 2.0 * ARM_RADIUS;
  let mut limb = |radius: f64, length: f64, east: f64, foot: f64| {
    mesh.add(
      &capsule(radius, length, SIDES, RINGS).moved(Vec3::new(x + east, foot, z)),
      &paint,
      Shading::Soft,
    );
  };

  limb(LEG_RADIUS, LEG_LENGTH, -LEG_RADIUS, 0.0);
  limb(LEG_RADIUS, LEG_LENGTH, LEG_RADIUS, 0.0);
  limb(
    TRUNK_RADIUS,
    shoulder + ARM_RADIUS - LEG_LENGTH + TRUNK_RADIUS,
    0.0,
    LEG_LENGTH - TRUNK_RADIUS,
  );
  limb(
    ARM_RADIUS,
    ARM_LENGTH,
    -HALF_SHOULDERS,
    shoulder + ARM_RADIUS - ARM_LENGTH,
  );
  limb(
    ARM_RADIUS,
    ARM_LENGTH,
    HALF_SHOULDERS,
    shoulder + ARM_RADIUS - ARM_LENGTH,
  );
  mesh.add(
    &ball(HEAD_RADIUS, 2).moved(Vec3::new(x, FIGURE_HEIGHT - HEAD_RADIUS, z)),
    &paint,
    Shading::Round,
  );
  mesh
}
