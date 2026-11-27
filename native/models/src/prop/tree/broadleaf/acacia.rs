//! The umbrella thorn: `acacia_a`.

use crate::prop::tree::palette::{ACACIA_BARK, ACACIA_LEAF, ACACIA_LEAF_YOUNG};
use crate::prop::tree::sizes::ACACIA_HEIGHT;
use crate::prop::tree::timber::{Bark, Foot};

use super::habit::{Habit, Leaves};

/// An umbrella thorn (*Vachellia tortilis*) of the savanna: a short, leaning, rough
/// bole that divides low into a few stems, which rise at 45 degrees like the ribs of a
/// vase and spread into a flat parasol a metre or two deep and much wider than the
/// tree is tall.
pub(super) const HABIT: Habit = Habit {
  height: ACACIA_HEIGHT,
  // 0.38 m through: umbrella thorns of 7 to 8 m measure 0.3 to 0.5 m.
  trunk_radius: 0.19,
  // It divides at about a man's height.
  fork_height: 2.0,
  // Seldom upright: five or six degrees off plumb.
  lean: 0.1,
  // No leader at all: the bole ends in its stems.
  leader: 0.06,
  limbs: 4,
  limb_degrees: 42.0,
  // The stems run three quarters of the way to the parasol's edge before they divide.
  limb_share: 0.75,
  fork_taper: 0.9,
  crown_middle: 6.6,
  // A parasol 11 m across over a 7.5 m tree.
  crown_radius: 5.5,
  // And about 2 m deep.
  crown_foot: 5.5,
  lumpiness: 0.15,
  // So shallow a crown is lit all through.
  shade_depth: 0.3,
  floor: -1.0,
  lights: 2000,
  step: 0.3,
  reach: 2.0,
  taken: 0.4,
  straightness: 0.5,
  droop: 0.0,
  upturn: 0.0,
  pipe: 2.0,
  // Dark, rough, deeply fissured bark from a young age.
  bark: Bark {
    ridge_spacing: 0.03,
    furrow_depth: 0.012,
    ridged_from: 0.06,
  },
  foot: Foot {
    swell: 0.15,
    lobe_reach: 0.25,
    lobes: 4,
    sharpness: 1.5,
    height: 0.2,
    turn: 0.0,
  },
  root_run: 2.0,
  bark_color: ACACIA_BARK,
  leaves: Leaves {
    // 70,000 cards of 12 cm² are 86 m² over a parasol that shades 95 m²: with as much
    // again in shaded sprays, a leaf area index of 1.8, the thinnest crown of any tree
    // here, as a real umbrella thorn's (1 to 1.5) is.
    count: 46_000,
    // The leaves are twice-feathered, 2.5 to 4 cm long, and stand in bunches of two to
    // five at each node of the twig; a card is one bunch, 7 cm across. A single leaflet
    // is 2 mm long and no card could be one.
    length: 0.07,
    slender: 0.6,
    cluster: 4,
    rachis: 0.0,
    shoot: 0.4,
    // Held level, as a parasol's leaves are.
    splay_degrees: 80.0,
    hang: 0.0,
    color: ACACIA_LEAF,
    young: ACACIA_LEAF_YOUNG,
  },
  lianas: 0,
};
