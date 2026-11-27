//! A grown tree's joints as limbs.

use crate::prop::tree::limb::Limb;

use super::node::Node;

/// How much thicker a limb is where it leaves its parent than a step along, as a
/// share: the collar of wood a tree lays round the base of every branch.
const COLLAR: f64 = 1.25;

/// The limbs of a grown tree: at every joint the thickest shoot carries its limb on and
/// each other shoot starts a limb of its own, one order higher, whose first point is
/// the joint itself (inside the parent, so no gap shows where they meet). The trunk is
/// first; each limb ends in a point.
pub(super) fn limbs(nodes: &[Node]) -> Vec<Limb> {
  let mut children: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];

  for (at, node) in nodes.iter().enumerate() {
    if let Some(parent) = node.parent {
      children[parent].push(at);
    }
  }

  let mut limbs = Vec::new();
  // Each limb still to follow: the joint it leaves from, its first joint, its order.
  let mut waiting: Vec<(Option<usize>, usize, u32)> = vec![(None, 0, 0)];

  while let Some((from, first, order)) = waiting.pop() {
    let mut path = Vec::new();

    if let Some(from) = from {
      path.push((
        nodes[from].at,
        (nodes[first].radius * COLLAR).min(nodes[from].radius),
      ));
    }

    let mut at = first;

    loop {
      let main = children[at]
        .iter()
        .copied()
        .max_by(|&a, &b| nodes[a].tips.total_cmp(&nodes[b].tips));

      for &side in &children[at] {
        if Some(side) != main {
          waiting.push((Some(at), side, order + 1));
        }
      }

      match main {
        Some(next) => {
          path.push((nodes[at].at, nodes[at].radius));
          at = next;
        }
        None => {
          path.push((nodes[at].at, 0.0));

          break;
        }
      }
    }

    if path.len() >= 2 {
      limbs.push(Limb { path, order });
    }
  }

  limbs
}
