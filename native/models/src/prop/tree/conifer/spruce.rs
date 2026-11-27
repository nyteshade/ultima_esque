//! The spruce: `conifer_b`.

use crate::prop::tree::palette::SPRUCE_NEEDLES;
use crate::prop::tree::sizes::SPRUCE_HEIGHT;
use crate::prop::tree::timber::{Bark, Foot};

use super::kind::Conifer;

/// A white spruce (*Picea glauca*): taller and darker than the fir, its boughs sweeping
/// down from the trunk and turning up at their ends, with the branchlets hanging from
/// them and the needles standing all round every twig.
pub(super) const SPRUCE: Conifer = Conifer {
  height: SPRUCE_HEIGHT,
  // 40 cm through: white spruces of 18 to 20 m measure 30 to 45 cm.
  trunk_radius: 0.2,
  // The lowest boughs of a spruce in the open hang to within a metre or two of the
  // ground.
  crown_foot: 1.4,
  // A crown 6 m across, under a third of the height.
  crown_radius: 3.0,
  taper: 0.8,
  // A leader's growth of 40 to 45 cm a year: about 42 whorls.
  whorl_spacing: 0.42,
  whorl: 6,
  // A spruce bough rises from the trunk, droops under its own weight and turns up at
  // its tip: the old ones leave a little above level and sag a third of their length,
  // the young ones leave well above it.
  pitch_degrees: (12.0, 45.0),
  sag: 0.34,
  upturn: 0.26,
  // Side branchlets 16 cm apart along a bough, each with a shoot every 8.5 cm, all
  // round: a spruce's hanging fringe is dense.
  branchlet_spacing: 0.16,
  branchlet_share: 0.42,
  // Branchlets hang from the bough like a fringe.
  hang: 0.55,
  // White spruce needles are 1.2 to 2 cm long, stiff, four-sided and all round the
  // twig.
  needle: 0.018,
  twig: 0.16,
  twig_spacing: 0.085,
  rank_degrees: -70.0,
  between_whorls: 3,
  // Thin, scaly grey-brown bark: plates 3 cm across, a few millimetres proud.
  bark: Bark {
    ridge_spacing: 0.03,
    furrow_depth: 0.006,
    ridged_from: 0.08,
  },
  foot: Foot {
    swell: 0.25,
    lobe_reach: 0.35,
    lobes: 5,
    sharpness: 1.5,
    height: 0.25,
    turn: 0.0,
  },
  needles: SPRUCE_NEEDLES,
  snow: 0.0,
};
