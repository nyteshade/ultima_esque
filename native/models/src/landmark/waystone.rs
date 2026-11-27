//! A waystone: a bright upright ring on a stone plinth.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, MarkerKind, Model};
use crate::shape::{lathe, torus};

use super::kit::{Kit, full_width};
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

/// How many pieces the ring is cut into on the horizon, and the fewest at any
/// distance: a pentagon still reads as a ring, and leaves the horizon stand-in the
/// triangles for a ring square in section.
const HORIZON_SEGMENTS: usize = 5;

/// Sides of the plinth before the horizon level's own halvings: it is drawn five-sided
/// there.
const HORIZON_PLINTH: usize = 40;

/// Sides of the great ring's section on the horizon: four, a square, whose corners
/// and flats come in pairs and leave it as wide seen face on as edge on.
const HORIZON_RING_SIDES: usize = 4;

/// Seed of the socket stone's tooling. Any fixed number serves.
const SEED: u32 = 2_901;

/// Builds the waystone.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(FIELD_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let upright = Frame::IDENTITY
    .turned_about(Vec3::X, FRAC_PI_2)
    .moved(Vec3::new(0.0, RING_HEIGHT, 0.0));
  // A ring cut to few pieces is drawn a little larger and thicker, so that it stays
  // as wide and as stout as the round one it stands for.
  // The inner ring is drawn at every level but the horizon: thin as it is, it is as
  // long as the great ring. On the horizon the outer is made stouter by what the inner
  // covered.
  let inner = !kit.is_horizon();
  let stouter = if !inner {
    1.0 + INNER_RADIUS * INNER_THICKNESS / (RING_RADIUS * RING_THICKNESS)
  } else {
    1.0
  };
  let ring = |radius: f64, thickness: f64, kit: &Kit| {
    // The ring's section is as round as a rod's at every level but the horizon, so
    // that it is as stout seen face on as from the side; on the horizon only its
    // colour is seen.
    let sides = if kit.is_horizon() {
      HORIZON_RING_SIDES
    } else {
      kit.round_sides(RING_SIDES)
    };
    let segments = if kit.is_horizon() {
      HORIZON_SEGMENTS
    } else {
      kit.sides(RING_SEGMENTS).max(HORIZON_SEGMENTS)
    };

    // Made stouter in its own plane only: seen edge on, or from above, it is as thick
    // as ever.
    torus(
      radius * full_width(segments),
      thickness * full_width(sides) * stouter,
      segments,
      sides,
    )
    .placed(&upright)
    .placed(&Frame::IDENTITY.scaled(Vec3::new(1.0, 1.0, 1.0 / stouter)))
  };

  if kit.is_horizon() {
    kit.add(
      &kit.turned(
        &[(PLINTH_FOOT, 0.0), (PLINTH_TOP, PLINTH_HEIGHT)],
        HORIZON_PLINTH,
      ),
      &stone,
      Shading::Flat,
    );
  } else {
    // Two steps of dressed stone, eight-sided, the upper carrying the ring.
    let (step, tread) = (PLINTH_HEIGHT * 0.45, (PLINTH_FOOT - PLINTH_TOP) * 0.9);

    kit.add(
      &lathe(
        &[
          (PLINTH_FOOT, 0.0),
          (PLINTH_FOOT - 0.03, step),
          (PLINTH_FOOT - tread, step),
          (PLINTH_TOP, PLINTH_HEIGHT),
        ],
        PLINTH_SIDES,
      ),
      &stone,
      Shading::Flat,
    );

    {
      // The socket stone the ring's foot is let into, half a metre through: it is
      // seen at every level but the horizon.
      kit.hewn_at(
        [
          RING_THICKNESS * 4.0,
          RING_HEIGHT - RING_RADIUS - PLINTH_HEIGHT + RING_THICKNESS,
          0.5,
        ],
        Vec3::Y * PLINTH_HEIGHT,
        (0.08, 0.008),
        &stone,
        SEED,
      );
    }
  }

  kit.add(
    &ring(RING_RADIUS, RING_THICKNESS, &kit),
    &Paint::new(RING_GLOW, Surface::Glow),
    Shading::Soft,
  );

  if inner {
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
      flame: [0.0; 2],
    },
    Vec3::new(0.0, RING_HEIGHT, 0.0),
  );
  kit.finish()
}
