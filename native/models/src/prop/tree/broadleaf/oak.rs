//! The oak: `broadleaf_a`.

use crate::prop::tree::palette::{BROADLEAF_BARK, OAK_LEAF, OAK_LEAF_YOUNG};
use crate::prop::tree::sizes::OAK_HEIGHT;
use crate::prop::tree::timber::{Bark, Foot};

use super::habit::{Habit, Leaves};

/// An open-grown pedunculate oak (*Quercus robur*) of about seventy years: a short,
/// stout bole that divides at twice a man's height into a few heavy limbs, and a
/// rounded crown wider than the tree is tall, its lowest boughs sagging to head height.
pub(super) const HABIT: Habit = Habit {
  height: OAK_HEIGHT,
  // 0.76 m through at breast height. Open-grown trees carry a crown about twenty times
  // as wide as their trunk is thick (Dawkins 1963; Hasenauer 1997, "Dimensional
  // relationships of open-grown trees in Austria"), and this crown is 15 m.
  trunk_radius: 0.38,
  // An oak grown in the open branches low, at 2 to 3 m; browsing keeps it at 3.
  fork_height: 3.0,
  // Field oaks stand a degree or two off plumb.
  lean: 0.03,
  // An oak loses its leader young: it runs on a quarter of the way and is one limb
  // among the others.
  leader: 0.25,
  // Four to six heavy limbs.
  limbs: 5,
  // Oak limbs leave wide, 50 to 60 degrees from upright, and arch.
  limb_degrees: 55.0,
  limb_share: 0.45,
  // A bole keeps about four fifths of its cross-section up to its first limbs.
  fork_taper: 0.8,
  // Widest low in the crown, where the oldest limbs reach farthest.
  crown_middle: 11.4,
  // Half of the 15 m spread above: a mature open-grown oak's crown is 15 to 25 m across,
  // and this one is 15 m, at the narrow end of that.
  crown_radius: 7.6,
  // A mature oak's crown begins about a third of the way up, at 7 m on a 24 m tree; the
  // boughs' ends sag lower.
  crown_foot: 7.2,
  lumpiness: 0.28,
  // Leaves need about a fifth of full light; under a full oak crown that is passed
  // 2 to 3 m in, so the outer 45% of a 7 m crown is leafy and the rest bare.
  shade_depth: 0.55,
  // Hollow beneath within about 40 degrees of straight down.
  floor: -0.75,
  lights: 2600,
  // A twig's yearly growth on an old oak is 10 to 20 cm; a step is two or three years.
  step: 0.35,
  reach: 2.4,
  taken: 0.5,
  // Oak limbs are crooked: each year's shoot goes where the light is.
  straightness: 0.3,
  // The ends of an oak's lowest boughs hang half a metre below where they left.
  droop: 0.05,
  upturn: 0.25,
  // Da Vinci's rule. Measured trees give 1.8 to 2.3 (Minamino and Tateno 2014,
  // "Tree branching: Leonardo da Vinci's rule versus biomechanical models").
  pipe: 2.0,
  // Oak bark at this age: ridges 4 to 5 cm apart, furrows 2 cm deep; boughs under
  // 30 cm through are still smooth enough to draw round.
  bark: Bark {
    ridge_spacing: 0.045,
    furrow_depth: 0.02,
    ridged_from: 0.16,
  },
  // The root flare of an open-grown oak is half as wide again as the bole and gone by
  // knee height, gathered into the six or so main roots.
  foot: Foot {
    swell: 0.2,
    lobe_reach: 0.5,
    lobes: 6,
    sharpness: 1.6,
    height: 0.3,
    turn: 0.0,
  },
  root_run: 3.0,
  bark_color: BROADLEAF_BARK,
  leaves: Leaves {
    // 40,000 sun leaves of 78 cm² are 312 m² over a crown that shades 314 m²: a leaf area
    // index of 1, and the shade leaves behind them nearly twice that, against the 4 to 5 of
    // a real oak. A crown 20 m across needs more leaves than a 15 m one did, and each card
    // stands for the leaves behind it that no budget could draw, so the cards are drawn
    // larger (see `length`).
    count: 40_000,
    // A pedunculate oak's leaf is 7 to 14 cm long and three fifths as wide, and its
    // lobed outline fills two thirds of that; the kite it is drawn as has the leaf's
    // area, which makes it four fifths as wide as long. Drawn at 24 cm: the large end of
    // that, and two thirds over, because one card stands for the leaves behind it and the
    // crown it closes is 15 m across and 17 m deep.
    length: 0.24,
    slender: 0.8,
    // Oak leaves crowd at the ends of their shoots, five to nine together, on a short
    // spiral; drawn as rosettes of three, two or three to a shoot's end, so that the leaves of
    // one rosette do not lie over one another.
    cluster: 3,
    rachis: 0.0,
    // The leafy shoots of the last two or three years, which are too thin to draw,
    // reach 30 to 60 cm from the twig that is.
    shoot: 0.6,
    splay_degrees: 65.0,
    hang: 0.15,
    color: OAK_LEAF,
    young: OAK_LEAF_YOUNG,
  },
  lianas: 0,
};
