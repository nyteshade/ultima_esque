//! A kennel: the dished stone channel that drains a street.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::{real, whole};
use crate::shape::prism;

use crate::landmark::kit::{Chance, Kit};
use crate::landmark::palette::{FIELD_STONE, STONE_MOTTLE, WATER};

/// Width of the channel's stones and their height above the ground, in metres: an
/// 18 in channel standing 2 in proud, to be stepped over without thought.
const STONE: (f64, f64) = (0.46, 0.05);

/// How far the dish is sunk below the stones' top at its middle, in metres.
const DISH: f64 = 0.035;

/// Length of one channel stone, in metres, and the joint between two.
const LENGTH: (f64, f64) = (0.75, 0.012);

/// How many pieces the dish is cut into across, up close.
const DISH_CUTS: usize = 6;

/// The fewest pieces the dish is cut into across: two, a vee whose foot is the
/// trickle.
const FEWEST_DISH_CUTS: usize = 2;

/// Half the width of the trickle of water in the dish, in metres.
const TRICKLE: f64 = 0.06;

/// Seed of the stones' colours. Any fixed number serves.
const SEED: u32 = 7_903;

/// Builds a kennel `length` metres long, running along x.
pub(super) fn build(length: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(FIELD_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let half = STONE.0 / 2.0;
  let count = if kit.is_near() {
    whole(length / LENGTH.0).max(1)
  } else {
    1
  };
  let each = length / real(count);
  // Never fewer than two pieces, so that even on the horizon the dish falls to the
  // trickle along its middle and the water shows.
  let cuts = kit.bands(DISH_CUTS).max(FEWEST_DISH_CUTS);
  let mut section = vec![(-half, 0.0), (half, 0.0)];
  let mut chance = Chance::new(SEED, 0);

  for cut in 0..=cuts {
    let across = 1.0 - 2.0 * real(cut) / real(cuts);

    section.push((half * across, STONE.1 - DISH * (1.0 - across * across)));
  }

  for at in 0..count {
    let from = real(at) * each - length / 2.0 + LENGTH.1 / 2.0;

    kit.add(
      &prism(
        &section,
        Vec3::X * from,
        Vec3::X * (from + each - LENGTH.1),
        Vec3::Y,
      ),
      &stone.toned(chance.tone(0.1)),
      Shading::Soft,
    );
  }

  {
    kit.boxed(
      [length - LENGTH.1, STONE.1 - DISH + 0.006, TRICKLE * 2.0],
      Vec3::ZERO,
      &Paint::new(WATER, Surface::Water),
    );
  }

  kit.finish()
}
