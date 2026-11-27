//! The frame a broadleaf's crown grows on: its trunk, its leader and its heavy limbs.

use std::f64::consts::TAU;

use world::rng::Mulberry32;

use crate::math::Vec3;
use crate::number::{nearest, real};
use crate::prop::tree::chance::{GOLDEN_ANGLE, between, spoke};

use super::envelope::Envelope;
use super::habit::Habit;
use super::node::Node;

/// How much a heavy limb's angle and length differ from one limb to the next, as a share
/// either way: no two limbs of a tree leave alike.
const LIMB_VARIETY: f64 = 0.2;

/// How much of a metre of "up" a heavy limb gains for each metre it grows: limbs leave
/// at their angle and arch upward, since their ends grew toward the light.
const LIMB_ARCH: f64 = 0.06;

/// How far a trunk or limb wanders from its line at each step, as a share of the step:
/// enough that no stem is ruled, too little to kink it.
const WANDER: f64 = 0.08;

/// The share of the leader's length, from the fork up, along which the heavy limbs
/// leave: they are spread over its lower two thirds, the top third being the leader's
/// own.
const LIMBS_ALONG_LEADER: f64 = 0.66;

/// The most steps taken to find a crown's outline along a line: far more than any crown
/// is wide in steps.
const MOST_STEPS: usize = 400;

/// The trunk, leader and heavy limbs of a tree of the given habit, as joints from the
/// foot up. The trunk's joints below the fork are bare. `lean` is how far the trunk
/// stands off upright, as metres sideways for each metre up.
pub(super) fn scaffold(
  habit: &Habit,
  envelope: &Envelope,
  lean: Vec3,
  rng: &mut Mulberry32,
) -> Vec<Node> {
  let mut nodes = vec![Node::new(Vec3::ZERO, None, Vec3::Y, true)];
  let top = envelope.center.y + envelope.above;
  let leader_top = habit.fork_height + habit.leader * (top - habit.fork_height);
  let steps = nearest(leader_top / habit.step).max(2);
  let fork_step = nearest(habit.fork_height / habit.step).clamp(1, steps);
  // The trunk and its leader: upright, leaning more the higher it goes.
  for step in 1..=steps {
    let share = real(step) / real(fork_step);
    let astray = spoke(Vec3::Y, between(rng, 0.0, TAU)) * WANDER;
    let last = nodes.len() - 1;

    let heading = (Vec3::Y + lean * share.min(1.0) + astray).unit_or(Vec3::Y);

    nodes.push(Node::new(
      nodes[last].at + heading * habit.step,
      Some(last),
      heading,
      step < fork_step,
    ));
  }

  let turn = between(rng, 0.0, TAU);

  for limb in 0..habit.limbs {
    // Limbs leave in turn up the leader, each a golden angle round from the last.
    let along = if habit.limbs > 1 {
      real(limb) / real(habit.limbs - 1)
    } else {
      0.0
    };
    let from = (fork_step + nearest(real(steps - fork_step) * LIMBS_ALONG_LEADER * along))
      .min(nodes.len() - 1);
    let vary = |rng: &mut Mulberry32| between(rng, 1.0 - LIMB_VARIETY, 1.0 + LIMB_VARIETY);
    let angle = (habit.limb_degrees * vary(rng)).to_radians();
    let out = spoke(Vec3::Y, turn + GOLDEN_ANGLE * real(limb));
    let mut heading = Vec3::Y * angle.cos() + out * angle.sin();
    let length =
      to_outline(envelope, nodes[from].at, heading, habit.step) * habit.limb_share * vary(rng);
    let mut last = from;

    for _ in 0..nearest(length / habit.step).max(1) {
      let astray = spoke(heading, between(rng, 0.0, TAU)) * WANDER;

      heading = (heading + Vec3::Y * LIMB_ARCH + astray).unit_or(heading);
      nodes.push(Node::new(
        nodes[last].at + heading * habit.step,
        Some(last),
        heading,
        false,
      ));
      last = nodes.len() - 1;
    }
  }

  nodes
}

/// How far it is from `from` along `heading` to where the line leaves the crown, in
/// metres, found by stepping `step` at a time. A start below the crown (a fork under a
/// high umbrella) first runs up into it. Nothing for a line that never enters.
fn to_outline(envelope: &Envelope, from: Vec3, heading: Vec3, step: f64) -> f64 {
  let (mut far, mut entered) = (0.0, false);

  for _ in 0..MOST_STEPS {
    let inside = envelope.depth(from + heading * (far + step)) < 1.0;

    if entered && !inside {
      return far;
    }

    entered |= inside;
    far += step;
  }

  if entered { far } else { 0.0 }
}
