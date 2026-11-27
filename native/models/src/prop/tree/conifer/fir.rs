//! The fir: `conifer_a`.

use crate::prop::tree::palette::FIR_NEEDLES;
use crate::prop::tree::sizes::FIR_HEIGHT;
use crate::prop::tree::timber::{Bark, Foot};

use super::kind::Conifer;

/// A balsam fir (*Abies balsamea*) grown in the open: a dense, regular spire, a third
/// as wide as it is tall, clothed to the ground, its boughs level and flat-sprayed
/// below and reaching up toward the top.
pub(super) const FIR: Conifer = Conifer {
  height: FIR_HEIGHT,
  // 28 cm through: balsam firs of 12 to 15 m measure 20 to 30 cm at breast height.
  trunk_radius: 0.14,
  // In the open a fir keeps its boughs low, but the lowest, shaded and browsed, die
  // back: a metre of bare trunk shows under the crown.
  crown_foot: 1.1,
  // A crown 4.6 m across: a third of the height, as a fir's is.
  crown_radius: 2.3,
  taper: 0.85,
  // The leader of a fir of this size grows 30 to 35 cm a year, and each year leaves a
  // whorl: about 37 of them.
  whorl_spacing: 0.33,
  // Four to six boughs in a whorl, and as many again between whorls, which are drawn
  // as part of them.
  whorl: 6,
  // A fir holds its boughs out flat in tiers: the old ones at the foot level or a
  // little below, the young ones at the top reaching up.
  pitch_degrees: (-6.0, 35.0),
  sag: 0.1,
  upturn: 0.06,
  // Side branchlets 12 cm apart along a bough, and on each of them a shoot every 6 cm
  // to either side: a fir's sprays are dense and flat.
  branchlet_spacing: 0.12,
  branchlet_share: 0.5,
  hang: 0.05,
  // Balsam fir needles are 1.5 to 2.5 cm long, in two flat ranks on shaded twigs.
  needle: 0.022,
  twig: 0.16,
  twig_spacing: 0.06,
  // A fir in the open carries its shoots swept up from the bough, brush-like.
  rank_degrees: 60.0,
  between_whorls: 4,
  // Smooth grey bark with resin blisters; only an old butt is furrowed, shallowly.
  bark: Bark {
    ridge_spacing: 0.035,
    furrow_depth: 0.006,
    ridged_from: 0.1,
  },
  foot: Foot {
    swell: 0.25,
    lobe_reach: 0.3,
    lobes: 4,
    sharpness: 1.5,
    height: 0.2,
    turn: 0.0,
  },
  needles: FIR_NEEDLES,
  snow: 0.0,
};
