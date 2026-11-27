//! Growing a crown toward the light.
//!
//! The space-colonization rule of Runions, Lane and Prusinkiewicz ("Modeling Trees with
//! a Space Colonization Algorithm", 2007): the crown's space is strewn with points of
//! light; at each turn every point draws the nearest joint within reach, each joint so
//! drawn puts out one step of shoot toward the points that drew it, and a point a shoot
//! has come near is taken and draws no more. Branches divide where the light lies two
//! ways, fill the space evenly and never grow into a place already filled, which is how
//! a real crown comes to be closed outside and bare within.

use std::collections::BTreeMap;

use world::js_number::to_int32;

use crate::math::Vec3;

use super::habit::Habit;
use super::node::Node;

/// The most turns of growth: a crown is grown in a few dozen, and a point no shoot can
/// take must not keep the tree growing for ever.
const MOST_TURNS: usize = 200;

/// The most joints a tree may have, whatever its habit asks for.
const MOST_NODES: usize = 40_000;

/// A new joint nearer than this share of a step to a joint its parent already bears is
/// the same shoot grown twice, and is left out.
const SAME_SHOOT: f64 = 0.5;

/// The cell of space a point is in, for finding its neighbours without looking at every
/// joint.
type Cell = (i32, i32, i32);

/// The joints of a tree, with a grid over them to find those near a place.
struct Grown {
  /// Every joint.
  nodes: Vec<Node>,
  /// Which joints lie in each cell.
  cells: BTreeMap<Cell, Vec<usize>>,
  /// Side of a cell, in metres: the reach of a point of light.
  side: f64,
}

impl Grown {
  /// The cell a place is in.
  fn cell(&self, at: Vec3) -> Cell {
    let step = |value: f64| to_int32((value / self.side).floor());

    (step(at.x), step(at.y), step(at.z))
  }

  /// Adds a joint and says where it is in the list.
  fn add(&mut self, node: Node) -> usize {
    let cell = self.cell(node.at);

    self.nodes.push(node);
    self
      .cells
      .entry(cell)
      .or_default()
      .push(self.nodes.len() - 1);

    self.nodes.len() - 1
  }

  /// The joint nearest `at` that can put out a shoot and lies within `reach` metres,
  /// with its distance.
  fn nearest(&self, at: Vec3, reach: f64) -> Option<(usize, f64)> {
    let (x, y, z) = self.cell(at);
    let mut best: Option<(usize, f64)> = None;

    for cell in (-1..=1)
      .flat_map(|dx| (-1..=1).flat_map(move |dy| (-1..=1).map(move |dz| (x + dx, y + dy, z + dz))))
    {
      for &node in self.cells.get(&cell).map_or(&[][..], Vec::as_slice) {
        let apart = (self.nodes[node].at - at).length();

        if !self.nodes[node].bare && apart < reach && best.is_none_or(|(_, least)| apart < least) {
          best = Some((node, apart));
        }
      }
    }

    best
  }
}

/// Grows `nodes` (a tree's scaffold) toward the points of light `lights` by the habit's
/// step, reach and taking distance, and returns every joint, the scaffold's first.
pub(super) fn colonize(nodes: Vec<Node>, mut lights: Vec<Vec3>, habit: &Habit) -> Vec<Node> {
  let mut grown = Grown {
    nodes: Vec::with_capacity(nodes.len()),
    cells: BTreeMap::new(),
    side: habit.reach.max(habit.step),
  };

  for node in nodes {
    grown.add(node);
  }

  // Light the scaffold already stands in is taken before anything grows.
  lights.retain(|&light| grown.nearest(light, habit.taken).is_none());

  for _ in 0..MOST_TURNS {
    let mut drawn: BTreeMap<usize, Vec3> = BTreeMap::new();

    for &light in &lights {
      if let Some((node, _)) = grown.nearest(light, habit.reach) {
        let pull = (light - grown.nodes[node].at).unit_or(Vec3::Y);

        *drawn.entry(node).or_insert(Vec3::ZERO) = drawn.get(&node).map_or(pull, |sum| *sum + pull);
      }
    }

    let before = grown.nodes.len();

    for (&node, &pull) in &drawn {
      let parent = grown.nodes[node];
      let heading = (pull.unit_or(parent.heading) + parent.heading * habit.straightness)
        .unit_or(parent.heading);
      let at = parent.at + heading * habit.step;
      let twice = grown.nodes.iter().skip(node + 1).any(|other| {
        other.parent == Some(node) && (other.at - at).length() < habit.step * SAME_SHOOT
      });

      if !twice && grown.nodes.len() < MOST_NODES {
        grown.add(Node::new(at, Some(node), heading, false));
      }
    }

    if grown.nodes.len() == before {
      break;
    }

    let mut fresh = Grown {
      nodes: Vec::new(),
      cells: BTreeMap::new(),
      side: grown.side,
    };

    for &node in &grown.nodes[before..] {
      fresh.add(node);
    }

    lights.retain(|&light| fresh.nearest(light, habit.taken).is_none());
  }

  grown.nodes
}
