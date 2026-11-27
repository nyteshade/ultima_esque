//! A stone stair up to a wall-walk: one straight flight built against a wall, with a
//! parapet on its open side.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::prism;

use crate::landmark::kit::Kit;
use crate::landmark::palette::{FIELD_STONE, GREY_STONE, STONE_MOTTLE};

/// The most a step rises and its going, in metres: 7.5 in by 11 in, the easy pitch
/// of a stair meant to be run up in mail.
const STEP: (f64, f64) = (0.19, 0.28);

/// Thickness of the parapet and its height above the nosings, in metres: breast
/// high, as a wall-walk's is.
const PARAPET: (f64, f64) = (0.3, 0.95);

/// The least width of the stair, in metres: one man with a shield.
const LEAST_WIDTH: f64 = 0.7;

/// How the steps are worn: hollows a hand and a half across and 6 mm deep.
const DRESSED: (f64, f64) = (0.25, 0.006);

/// Seed of the stones. Any fixed number serves.
const SEED: u32 = 7_904;

/// Builds a stair that climbs `height` metres from west to east, `width` metres wide
/// between the wall it is built against (on its north side) and its parapet.
pub(super) fn build(height: f64, width: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(FIELD_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let tread = Paint::new(GREY_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let width = width.max(LEAST_WIDTH);
  let steps = whole((height / STEP.0).ceil()).max(1);
  let rise = height / real(steps);
  let run = real(steps) * STEP.1;
  let full = width + PARAPET.0;
  // The walked width lies to the north; the parapet takes the south edge.
  let (walk, guard) = (-PARAPET.0 / 2.0, full / 2.0 - PARAPET.0 / 2.0);

  kit.collide(Collider::rect(
    0.0,
    guard,
    run / 2.0,
    PARAPET.0 / 2.0,
    height + PARAPET.1,
  ));

  if kit.is_close() {
    for step in 0..steps {
      let x = (real(step) + 0.5) * STEP.1 - run / 2.0;
      let top = rise * real(step + 1);

      kit.collide(Collider::rect(x, walk, STEP.1 / 2.0, width / 2.0, top));
      kit.hewn_at(
        [STEP.1, top, width],
        Vec3::new(x, 0.0, walk),
        DRESSED,
        if step % 2 == 0 { &tread } else { &stone },
        SEED + u32::try_from(step).unwrap_or(0),
      );
    }
  } else {
    // From far off the flight is fewer, larger steps, still a flight of level treads:
    // a ramp would be turned to the light as no tread is.
    let flights = kit.bands(steps);
    let (up, going) = (height / real(flights), run / real(flights));
    let mut section = vec![(-run / 2.0, 0.0), (run / 2.0, 0.0)];

    for step in (1..=flights).rev() {
      let top = up * real(step);

      section.push((-run / 2.0 + going * real(step), top));
      section.push((-run / 2.0 + going * real(step - 1), top));
    }

    kit.collide(Collider::rect(0.0, walk, run / 2.0, width / 2.0, height));
    kit.add(
      &prism(
        &section,
        Vec3::Z * (walk - width / 2.0),
        Vec3::Z * (walk + width / 2.0),
        Vec3::Y,
      ),
      &stone,
      Shading::Flat,
    );
  }

  // The parapet rakes with the flight and ends level at the head.
  let rake = [
    (-run / 2.0, 0.0),
    (run / 2.0, 0.0),
    (run / 2.0, height + PARAPET.1),
    (-run / 2.0 + STEP.1, rise + PARAPET.1),
    (-run / 2.0, rise + PARAPET.1 * 0.6),
  ];

  kit.add(
    &prism(
      &rake,
      Vec3::Z * (guard - PARAPET.0 / 2.0),
      Vec3::Z * (guard + PARAPET.0 / 2.0),
      Vec3::Y,
    ),
    &stone,
    Shading::Flat,
  );
  kit.finish()
}
