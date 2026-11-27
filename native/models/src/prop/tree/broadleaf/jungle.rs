//! The rainforest giant: `jungle_a`.

use crate::prop::tree::palette::{JUNGLE_BARK, JUNGLE_LEAF, JUNGLE_LEAF_YOUNG};
use crate::prop::tree::sizes::JUNGLE_HEIGHT;
use crate::prop::tree::timber::{Bark, Foot};

use super::habit::{Habit, Leaves};

/// A canopy tree of lowland rainforest, a young kapok (*Ceiba pentandra*): a smooth
/// grey column standing on plank buttresses, bare for three fifths of its height, then
/// a whorl of near-level limbs carrying a wide, shallow umbrella of a crown, with
/// lianas hanging from it.
pub(super) const HABIT: Habit = Habit {
  height: JUNGLE_HEIGHT,
  // 1.1 m through above the buttresses, where a buttressed tree is measured.
  trunk_radius: 0.55,
  // Bare for three fifths of its height, as a tree that grew up through the canopy is.
  fork_height: 14.5,
  lean: 0.02,
  leader: 0.15,
  // Kapok limbs leave in whorls of five to eight.
  limbs: 7,
  // And stand nearly level: 65 to 75 degrees from upright.
  limb_degrees: 68.0,
  limb_share: 0.5,
  fork_taper: 0.85,
  crown_middle: 19.5,
  // An umbrella 20 m across.
  crown_radius: 10.0,
  crown_foot: 16.0,
  lumpiness: 0.26,
  shade_depth: 0.5,
  floor: -0.5,
  lights: 3000,
  step: 0.5,
  reach: 3.2,
  taken: 0.7,
  straightness: 0.5,
  droop: 0.03,
  upturn: 0.2,
  pipe: 2.0,
  // Thin, smooth grey bark, faintly ringed: its furrows are under a centimetre deep.
  bark: Bark {
    ridge_spacing: 0.06,
    furrow_depth: 0.008,
    ridged_from: 0.3,
  },
  // Plank buttresses: five flanges a hand thick that stand 2.5 m out from the trunk
  // at the ground and run up it to about 3 m.
  foot: Foot {
    swell: 0.1,
    lobe_reach: 3.6,
    lobes: 5,
    sharpness: 10.0,
    height: 1.1,
    turn: 0.0,
  },
  root_run: 0.0,
  bark_color: JUNGLE_BARK,
  leaves: Leaves {
    // 80,000 leaflets of 51 cm² are 410 m² over a crown that shades 314 m²: a leaf
    // area index of 1.3 drawn, against a rainforest canopy's 5 or more.
    count: 44_000,
    // A kapok leaf is a hand of five to nine leaflets, each 8 to 20 cm long; the
    // commonest leaf of the rainforest canopy is of that size (Raunkiaer's mesophyll).
    length: 0.2,
    // (Two fifths as wide; the kite that has an oval leaflet's area is half.)
    slender: 0.5,
    cluster: 5,
    rachis: 0.0,
    shoot: 0.7,
    splay_degrees: 70.0,
    hang: 0.35,
    color: JUNGLE_LEAF,
    young: JUNGLE_LEAF_YOUNG,
  },
  lianas: 7,
};
