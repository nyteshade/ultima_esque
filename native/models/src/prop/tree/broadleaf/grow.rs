//! Growing one individual of a broadleaf: its joints, thickened and bent.

use std::f64::consts::TAU;

use world::rng::Mulberry32;

use crate::math::Vec3;
use crate::prop::tree::chance::{any_bearing, between};
use crate::prop::tree::timber::Foot;

use super::colonize::colonize;
use super::envelope::Envelope;
use super::habit::Habit;
use super::node::Node;
use super::pipe::{bend, thicken};
use super::scaffold::scaffold;

/// How much one individual's crown width, fork height and widest height differ from the
/// habit's, as a share either way: trees of one species and age differ by about a tenth
/// in every measure.
const INDIVIDUAL: f64 = 0.1;

/// One grown tree.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Grown {
  /// The habit of this individual.
  pub(super) habit: Habit,
  /// The space its crown fills.
  pub(super) envelope: Envelope,
  /// Its joints, foot first, each with its radius.
  pub(super) nodes: Vec<Node>,
}

/// The habit of one individual: the species' habit with its measures varied.
fn individual(habit: &Habit, rng: &mut Mulberry32) -> Habit {
  let mut vary = |value: f64| value * between(rng, 1.0 - INDIVIDUAL, 1.0 + INDIVIDUAL);

  Habit {
    crown_radius: vary(habit.crown_radius),
    fork_height: vary(habit.fork_height),
    crown_middle: vary(habit.crown_middle),
    limb_degrees: vary(habit.limb_degrees),
    foot: Foot {
      turn: between(rng, 0.0, TAU),
      ..habit.foot
    },
    ..*habit
  }
}

/// Grows one individual of the species `species` from `rng`: the same generator state
/// always gives the same tree, at every level of detail.
pub(super) fn grow(species: &Habit, rng: &mut Mulberry32) -> Grown {
  let habit = individual(species, rng);
  let lean = any_bearing(rng) * habit.lean;
  let envelope = Envelope::new(
    lean * habit.crown_middle + Vec3::Y * habit.crown_middle,
    habit.crown_radius,
    habit.height - habit.crown_middle,
    habit.crown_middle - habit.crown_foot,
    habit.lumpiness,
    rng,
  );
  let frame = scaffold(&habit, &envelope, lean, rng);
  let lights = (0..habit.lights)
    .map(|_| envelope.sample(habit.shade_depth, habit.floor, rng))
    .collect();
  let mut nodes = colonize(frame, lights, &habit);

  thicken(&mut nodes, &habit);
  bend(&mut nodes, &habit, envelope.center);

  Grown {
    habit,
    envelope,
    nodes,
  }
}
