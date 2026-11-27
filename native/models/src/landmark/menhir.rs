//! A menhir inside a ring of lesser standing stones.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::{Shape, tube};

use super::kit::{Chance, Kit, hewn_cells, rock_paint};
use super::palette::{FIELD_STONE, GREY_STONE, LICHEN};

/// The great stone: its height above ground, its width and its thickness, in metres.
/// Standing stones are slabs, two or three times as wide as they are thick; the tall
/// ones of Brittany and the Hebrides stand 4 to 6 m, with a fifth to a third as much
/// again in the ground. Same height as `renderer/models/landmarks/menhir.js`.
const GREAT: [f64; 3] = [1.3, 4.5, 0.85];

/// How far the stones' feet go below the ground, in metres, so that none shows a gap
/// on a slope.
const BURIED: f64 = 0.3;

/// How far the great stone leans, in radians: 4°, as most do after four thousand
/// years.
const LEAN: f64 = 0.07;

/// How many stones stand in the ring, and the ring's radius in metres. Same values as
/// in menhir.js.
const RING: (usize, f64) = (7, 2.8);

/// The least and the most a ring stone stands, in metres, and its width and thickness
/// as shares of its height: waist to chest high, the size a few men raise with levers.
const RING_STONE: (f64, f64, f64, f64) = (0.8, 1.5, 0.62, 0.36);

/// How a stone narrows toward its head, as the share of its foot's size left at the
/// top, and how far its head is rounded off, as a share of its height.
const TAPER: (f64, f64) = (0.62, 0.12);

/// How the stones' faces are weathered: hollows about 15 cm apart and up to 5 cm
/// deep, the fluting and pitting of rain on granite.
const WEATHERED: (f64, f64) = (0.15, 0.05);

/// How many crusts of lichen grow on the great stone up close, and the radius of the
/// largest, in metres.
const LICHENS: (usize, f64) = (22, 0.2);

/// Radius of the three-sided stump that stands for a stone on the horizon, at its
/// foot and at its head, as shares of the stone's width: a triangle of that radius is
/// about as wide, seen from any side, as the slab is on average.
const SPIKE: (f64, f64) = (0.7, 0.46);

/// Seed of the stones. Same value as the first pass's.
const SEED: u32 = 8_101;

/// A standing stone `size` (width, height above ground, thickness): a hewn block
/// drawn in toward a rounded head, its foot below the ground.
fn stone(kit: &Kit, size: [f64; 3], seed: u32) -> Shape {
  let [wide, tall, thick] = size;
  let full = tall + BURIED;
  let grain = kit.grain(WEATHERED.0);
  let cut = |side: f64| whole((side / grain).ceil()).max(2);
  let cells = if kit.is_close() {
    [cut(wide), cut(full), cut(thick)]
  } else {
    [1, 3, 1]
  };
  let rough = if kit.is_close() {
    WEATHERED.1 * (tall / GREAT[1]).sqrt()
  } else {
    0.0
  };

  hewn_cells([wide, full, thick], cells, rough, seed)
    .moved(Vec3::Y * -BURIED)
    .bent(|point| {
      let share = ((point.y + BURIED) / full).clamp(0.0, 1.0);
      // Narrowing steadily, then quickly over the head.
      let head = ((share - (1.0 - TAPER.1)) / TAPER.1).max(0.0);
      let keep = (1.0 - (1.0 - TAPER.0) * share) * (1.0 - 0.5 * head * head);

      Vec3::new(point.x * keep, point.y, point.z * keep)
    })
}

/// Builds the menhir and its ring.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let granite = rock_paint(GREY_STONE);
  let mut chance = Chance::new(SEED, 0);
  let leaning = Frame::IDENTITY.turned_about(Vec3::Z, -LEAN).turned_y(0.3);

  kit.collide(Collider::round(0.0, 0.0, GREAT[0] / 2.0, GREAT[1]));
  if kit.is_horizon() {
    kit.add(
      &tube(
        &[
          (Vec3::Y * -BURIED, GREAT[0] * SPIKE.0),
          (
            Vec3::new(GREAT[1] * LEAN, GREAT[1], 0.0),
            GREAT[0] * SPIKE.1,
          ),
        ],
        3,
      )
      // A slab, not a pillar: thinner from the side than from the front.
      .bent(|point| Vec3::new(point.x, point.y, point.z * GREAT[2] / GREAT[0])),
      &granite,
      Shading::Flat,
    );
  } else {
    kit.place(stone(&kit, GREAT, SEED), &leaning, &granite, Shading::Soft);
  }

  for number in 0..RING.0 {
    let angle = TAU * (real(number) + 0.3) / real(RING.0) + chance.about(0.12);
    let place = Vec3::new(angle.cos(), 0.0, angle.sin()) * (RING.1 + chance.about(0.2));
    let tall = chance.between(RING_STONE.0, RING_STONE.1);
    let size = [tall * RING_STONE.2, tall, tall * RING_STONE.3];
    let lean = chance.about(0.12);
    let turn = -angle + chance.about(0.3);

    // A ring stone blocks by its narrowed waist, which also lies inside its lean.
    kit.collide(Collider::round(place.x, place.z, size[2] / 2.0, tall * 0.8));

    if kit.is_horizon() {
      // A ring stone on the horizon is a three-sided stump of its own height.
      kit.add(
        &tube(
          &[
            (place - Vec3::Y * BURIED, size[0] * SPIKE.0),
            (place + Vec3::Y * tall, size[0] * SPIKE.1),
          ],
          3,
        ),
        &granite,
        Shading::Flat,
      );

      continue;
    }

    // Each faces the middle with its broad side and leans its own way.
    let frame = Frame::IDENTITY
      .turned_about(Vec3::Z, lean)
      .turned_y(turn + std::f64::consts::FRAC_PI_2)
      .moved(place);

    kit.place(
      stone(&kit, size, chance.seed()),
      &frame,
      &rock_paint(FIELD_STONE).toned(chance.tone(0.1)),
      Shading::Soft,
    );
  }

  if kit.is_near() {
    // Lichen: flat crusts on the great stone's broad faces.
    let crust = Paint::new(LICHEN, Surface::Stone);

    for patch in 0..LICHENS.0 {
      let up = chance.between(0.3, GREAT[1] * 0.9);
      let keep = 1.0 - (1.0 - TAPER.0) * (up + BURIED) / (GREAT[1] + BURIED);
      let face = if patch % 2 == 0 { 1.0 } else { -1.0 };
      let size = LICHENS.1 * chance.between(0.3, 1.0);
      let frame = Frame::IDENTITY
        .scaled(Vec3::new(size, size * chance.between(0.6, 1.0), 0.012))
        .moved(Vec3::new(
          chance.about(GREAT[0] / 2.0 * keep * 0.8),
          up,
          face * GREAT[2] / 2.0 * keep,
        ))
        .then(&leaning);

      kit.rock(
        1.0,
        1,
        0.35,
        chance.seed(),
        &frame,
        &crust.toned(chance.tone(0.2)),
      );
    }
  }

  kit.finish()
}
