//! How thick each stem of a grown tree is.

use crate::math::Vec3;
use crate::number::real;

use super::habit::Habit;
use super::node::Node;

/// Height at which a trunk's thickness is measured, in metres: breast height, 1.3 m, as
/// foresters take it (the "DBH" of every height-to-girth table).
pub(super) const BREAST_HEIGHT: f64 = 1.3;

/// Gives every joint its radius by the pipe model (Shinozaki and others, 1964; da
/// Vinci's rule when the power is 2): a stem is a bundle of the pipes that feed its twig
/// ends, so its radius to the habit's power is the sum of its branches' radii to that
/// power. The twig's own radius is whatever makes the stem at the fork the habit's
/// trunk less its taper; below the fork the trunk thickens evenly down to its radius at
/// breast height and keeps that to the ground (its foot is flared when it is skinned).
pub(super) fn thicken(nodes: &mut [Node], habit: &Habit) {
  // Joints are listed parents first, so one pass from the end counts every twig end.
  for node in (0..nodes.len()).rev() {
    if nodes[node].tips == 0.0 {
      nodes[node].tips = 1.0;
    }

    if let Some(parent) = nodes[node].parent {
      nodes[parent].tips += nodes[node].tips;
    }
  }

  let fork = nodes.iter().rposition(|node| node.bare).unwrap_or(0);
  let fork_radius = habit.trunk_radius * habit.fork_taper.sqrt();
  let fork_height = nodes[fork].at.y.max(BREAST_HEIGHT + f64::MIN_POSITIVE);
  let twig = fork_radius / nodes[fork].tips.max(1.0).powf(1.0 / habit.pipe);

  for (at, node) in nodes.iter_mut().enumerate() {
    node.radius = if at <= fork {
      let share = ((node.at.y - BREAST_HEIGHT) / (fork_height - BREAST_HEIGHT)).clamp(0.0, 1.0);

      habit.trunk_radius + (fork_radius - habit.trunk_radius) * share
    } else {
      twig * node.tips.powf(1.0 / habit.pipe)
    };
  }
}

/// Bends a grown tree under its own weight and toward the light: every joint sags by
/// the habit's droop times the square of its distance out from the trunk (a loaded
/// cantilever's deflection grows faster than its length), and the last joints of every
/// twig turn up by the habit's upturn, most at the very tip.
pub(super) fn bend(nodes: &mut [Node], habit: &Habit, axis: Vec3) {
  let mut from_tip = vec![0_usize; nodes.len()];

  for node in (0..nodes.len()).rev() {
    if let Some(parent) = nodes[node].parent {
      // A joint's distance from the tip is that of its nearest twig end.
      let through = from_tip[node] + 1;

      if from_tip[parent] == 0 || through < from_tip[parent] {
        from_tip[parent] = through;
      }
    }
  }

  for (at, node) in nodes.iter_mut().enumerate() {
    if node.bare {
      continue;
    }

    let out = Vec3::new(node.at.x - axis.x, 0.0, node.at.z - axis.z).length();
    let sag = habit.droop * out * out / habit.crown_radius.max(f64::MIN_POSITIVE);
    let steps = from_tip[at];
    let lift = if steps < UPTURN_STEPS {
      let share = real(UPTURN_STEPS - steps) / real(UPTURN_STEPS);

      habit.upturn * share * share
    } else {
      0.0
    };

    node.at.y += lift - sag;
  }
}

/// How many steps back from a twig's tip the upturn reaches: the growth of the last few
/// years, which is all that is still supple enough to have followed the light.
const UPTURN_STEPS: usize = 4;
