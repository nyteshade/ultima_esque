//! A waystone: a bright upright ring on a stone plinth.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, MarkerKind, Model};
use crate::shape::{frustum, torus};

use super::kit::Kit;
use super::palette::{FIELD_STONE, STONE_MOTTLE};

/// Radius of the plinth at the ground, in metres. Same value as in
/// `renderer/models/landmarks/waystone.js`.
const PLINTH_FOOT: f64 = 1.8;

/// Radius of the plinth's top, in metres. Same value as in waystone.js.
const PLINTH_TOP: f64 = 1.5;

/// Height of the plinth, in metres. Same value as in waystone.js: two low steps.
const PLINTH_HEIGHT: f64 = 0.5;

/// How many sides the plinth has. Same value as in waystone.js: an octagon.
const PLINTH_SIDES: usize = 8;

/// Height of the ring's middle above the ground, in metres. Same value as in
/// waystone.js: the ring's foot then stands a little into the plinth.
const RING_HEIGHT: f64 = 2.9;

/// Radius of the great ring, in metres, to the middle of its thickness. Same value as in
/// waystone.js: a ring a rider could pass through.
const RING_RADIUS: f64 = 2.1;

/// Thickness of the great ring, as a radius in metres. Same value as in waystone.js.
const RING_THICKNESS: f64 = 0.22;

/// Radius of the thin inner ring, in metres. Same value as in waystone.js.
const INNER_RADIUS: f64 = 1.5;

/// Thickness of the inner ring, as a radius in metres. Same value as in waystone.js.
const INNER_THICKNESS: f64 = 0.08;

/// How many segments the great ring is cut into up close: at 2.1 m each is 0.27 m long.
const RING_SEGMENTS: usize = 48;

/// How many sides the ring's thickness has up close.
const RING_SIDES: usize = 10;

/// Colour of the great ring. Same value as in waystone.js.
const RING_GLOW: [u8; 3] = [0x7f, 0xe9, 0xff];

/// Colour of the inner ring. Same value as in waystone.js.
const INNER_GLOW: [u8; 3] = [0xd7, 0xfb, 0xff];

/// How strong the ring's light is, in the browser version's point-light units: the
/// altar's crystal, which glows the same colour, is 10
/// (`renderer/interiors/furniture/altar.js`).
const LIGHT_POWER: f64 = 10.0;

/// Builds the waystone.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(FIELD_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let upright = Frame::IDENTITY
    .turned_about(Vec3::X, FRAC_PI_2)
    .moved(Vec3::new(0.0, RING_HEIGHT, 0.0));
  let ring = |radius: f64, thickness: f64, kit: &Kit| {
    torus(
      radius,
      thickness,
      kit.sides(RING_SEGMENTS),
      kit.sides(RING_SIDES),
    )
    .placed(&upright)
  };

  kit.add(
    &frustum(
      PLINTH_FOOT,
      PLINTH_TOP,
      PLINTH_HEIGHT,
      if kit.is_horizon() {
        PLINTH_SIDES / 2
      } else {
        PLINTH_SIDES
      },
    ),
    &stone,
    Shading::Flat,
  );
  kit.add(
    &ring(RING_RADIUS, RING_THICKNESS, &kit),
    &Paint::new(RING_GLOW, Surface::Glow),
    Shading::Soft,
  );

  if kit.shows(INNER_THICKNESS * 2.0) {
    kit.add(
      &ring(INNER_RADIUS, INNER_THICKNESS, &kit),
      &Paint::new(INNER_GLOW, Surface::Glow),
      Shading::Soft,
    );
  }

  kit.collide(Collider::round(0.0, 0.0, PLINTH_FOOT, PLINTH_HEIGHT));
  kit.mark(
    MarkerKind::Light {
      color: RING_GLOW,
      power: LIGHT_POWER,
    },
    Vec3::new(0.0, RING_HEIGHT, 0.0),
  );
  kit.finish()
}
