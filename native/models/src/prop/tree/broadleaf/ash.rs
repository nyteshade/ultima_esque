//! The ash: `broadleaf_b`.

use crate::prop::tree::palette::{ASH_BARK, ASH_LEAF, ASH_LEAF_YOUNG};
use crate::prop::tree::sizes::ASH_HEIGHT;
use crate::prop::tree::timber::{Bark, Foot};

use super::habit::{Habit, Leaves};

/// A common ash (*Fraxinus excelsior*) of about forty years, grown in the open: a
/// clean grey bole, a leader that runs well up into the crown, a few stout limbs that
/// leave steeply and turn up at their ends, and a tall, airy crown of feathered leaves,
/// narrower than it is tall: in every way the oak's opposite.
pub(super) const HABIT: Habit = Habit {
  height: ASH_HEIGHT,
  // Half a metre through: an ash puts on height before girth, and a 14 m tree in the
  // open is 0.4 to 0.6 m at breast height.
  trunk_radius: 0.25,
  // Ash sheds its lower branches: a clean bole of 3 to 5 m.
  fork_height: 3.4,
  lean: 0.02,
  // The leader holds for most of the crown's height.
  leader: 0.7,
  limbs: 5,
  // Ash limbs ascend, 30 to 40 degrees from upright.
  limb_degrees: 35.0,
  limb_share: 0.5,
  fork_taper: 0.8,
  // Widest just above the middle of the crown: an egg, point up.
  crown_middle: 12.0,
  // A crown 10 m across on a 22 m tree: a mature ash's crown is 8 to 15 m across.
  crown_radius: 5.0,
  // An ash's crown begins about a third of the way up, at 7 m on a 22 m tree.
  crown_foot: 7.0,
  lumpiness: 0.3,
  // An ash casts light shade and keeps its leaves deeper into the crown than an oak.
  shade_depth: 0.35,
  floor: -0.7,
  lights: 1900,
  // Ash shoots are stout and long, 20 to 40 cm a year.
  step: 0.4,
  reach: 2.4,
  taken: 0.55,
  // Straight, sparsely divided limbs.
  straightness: 0.8,
  droop: 0.03,
  // The ends of an ash's branches sweep down and turn sharply up: its best-known mark.
  upturn: 0.4,
  pipe: 2.0,
  // Ash bark is smooth until thirty or forty years, then breaks into a fine lattice of
  // shallow ridges 3 cm apart.
  bark: Bark {
    ridge_spacing: 0.03,
    furrow_depth: 0.012,
    ridged_from: 0.1,
  },
  foot: Foot {
    swell: 0.15,
    lobe_reach: 0.3,
    lobes: 5,
    sharpness: 1.6,
    height: 0.25,
    turn: 0.0,
  },
  root_run: 2.2,
  bark_color: ASH_BARK,
  leaves: Leaves {
    // 72,000 leaflets of 20 cm² are 144 m² over a crown that shades 55 m²: a leaf area
    // index of 2.6 drawn, against the 3 to 4 of a real ash.
    count: 47_000,
    // An ash leaf is 20 to 35 cm long with nine to thirteen leaflets, each 5 to 12 cm
    // long and a third as wide; each card is one leaflet, drawn at 19 cm: the large end
    // of that, and a third over, because one card stands for the leaflets behind it and
    // the crown it closes is 10 m across and 15 m deep.
    length: 0.19,
    // (A third as wide; the kite that has a lance-shaped leaflet's area is two fifths.)
    slender: 0.4,
    cluster: 9,
    rachis: 0.3,
    // The leafy shoots of the last years reach half a metre from the twig that is
    // drawn.
    shoot: 0.5,
    splay_degrees: 55.0,
    hang: 0.3,
    color: ASH_LEAF,
    young: ASH_LEAF_YOUNG,
  },
  lianas: 0,
};
