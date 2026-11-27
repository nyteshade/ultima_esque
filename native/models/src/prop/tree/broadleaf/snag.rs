//! The dead tree: `deadtree_a`.

use crate::prop::tree::palette::DEAD_WOOD;
use crate::prop::tree::sizes::DEAD_TREE_HEIGHT;
use crate::prop::tree::timber::{Bark, Foot};

use super::habit::{Habit, Leaves};

/// A snag: what is left standing of an old oak some years dead. Its top has gone and
/// every limb has broken back to a stub or a bare, crooked arm; no twig is left. It is
/// grown as the living tree was, and then broken.
pub(super) const HABIT: Habit = Habit {
  height: DEAD_TREE_HEIGHT,
  // 0.5 m through: the bole of an oak that died at about sixty years, less its bark.
  trunk_radius: 0.25,
  fork_height: 2.3,
  // Dead trees lean: their roots are rotting.
  lean: 0.07,
  // The leader stands to the top, broken off there.
  leader: 0.8,
  limbs: 4,
  limb_degrees: 52.0,
  limb_share: 0.6,
  fork_taper: 0.8,
  crown_middle: 4.6,
  // The arms that are left reach 2.5 m.
  crown_radius: 2.6,
  crown_foot: 2.2,
  lumpiness: 0.3,
  shade_depth: 0.2,
  floor: -1.0,
  // Few points of light: only the main forks of the tree it was are grown.
  lights: 140,
  step: 0.35,
  reach: 2.2,
  taken: 0.6,
  straightness: 0.3,
  droop: 0.04,
  upturn: 0.0,
  pipe: 2.0,
  // Where bark is left it is deeply furrowed, and the bare wood beneath is checked
  // along the grain as it dries: the same relief, deeper.
  bark: Bark {
    ridge_spacing: 0.05,
    furrow_depth: 0.025,
    ridged_from: 0.08,
  },
  foot: Foot {
    swell: 0.2,
    lobe_reach: 0.5,
    lobes: 5,
    sharpness: 1.6,
    height: 0.3,
    turn: 0.0,
  },
  root_run: 2.6,
  bark_color: DEAD_WOOD,
  // No leaves.
  leaves: Leaves {
    count: 0,
    length: 0.0,
    slender: 0.0,
    cluster: 0,
    rachis: 0.0,
    shoot: 0.0,
    splay_degrees: 0.0,
    hang: 0.0,
    color: DEAD_WOOD,
    young: DEAD_WOOD,
  },
  lianas: 0,
};
