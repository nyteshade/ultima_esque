//! The snow-laden fir: `conifer_snow_a`.

use crate::prop::tree::palette::SNOW_FIR_NEEDLES;
use crate::prop::tree::sizes::SNOW_FIR_HEIGHT;
use crate::prop::tree::timber::{Bark, Foot};

use super::kind::Conifer;

/// A subalpine fir (*Abies lasiocarpa*) in winter: the narrowest spire of any conifer,
/// a quarter as wide as it is tall, its short stiff boughs pressed down by the snow
/// that lies on each of them.
pub(super) const SNOW_FIR: Conifer = Conifer {
  height: SNOW_FIR_HEIGHT,
  // 24 cm through: subalpine firs of 12 m measure 20 to 30 cm.
  trunk_radius: 0.12,
  // The lowest boughs, buried in snow each winter, are broken off: a little trunk shows.
  crown_foot: 0.9,
  // A crown 3 m across: the spire that sheds snow.
  crown_radius: 1.5,
  taper: 0.9,
  // At the tree line a leader grows 20 to 30 cm a year: about 44 whorls.
  whorl_spacing: 0.26,
  whorl: 5,
  // Under snow every bough hangs.
  pitch_degrees: (-30.0, 12.0),
  sag: 0.18,
  upturn: 0.0,
  // Side branchlets 11 cm apart, a short shoot every 6 cm: the subalpine fir's
  // sprays are short and crowded.
  branchlet_spacing: 0.11,
  branchlet_share: 0.5,
  hang: 0.15,
  // Subalpine fir needles are 1.5 to 3 cm long and curve upward round the twig.
  needle: 0.022,
  twig: 0.15,
  twig_spacing: 0.06,
  // A fir's shoots sweep up from its boughs, but under snow those of the third rank are
  // pressed down and hang beneath the bough: what shows of the needles from the side
  // is under the snow, and nothing green stands up through it.
  rank_degrees: -45.0,
  between_whorls: 2,
  bark: Bark {
    ridge_spacing: 0.035,
    furrow_depth: 0.005,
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
  needles: SNOW_FIR_NEEDLES,
  // A fall's worth of settled snow on a bough: 12 cm.
  snow: 0.12,
};
