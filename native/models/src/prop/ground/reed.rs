//! A clump of reeds: `reed_a`.

use crate::prop::PropSize;

use super::stalks::StalkLook;

/// A clump of common reed. Colours and the brown plume of `reed_a` in
/// `renderer/models/props/index.js`, whose lean is 0.14. Common reed (Phragmites
/// australis) stands 1.5–4 m with leaves 20–50 cm long and a feathery plume of 20–40 cm;
/// 2.0 m at the catalog's 0.8–1.4 gives 1.6–2.8 m. (The browser version's stood 1.5 m.)
pub(super) const REED_A: StalkLook = StalkLook {
  stalks: 8,
  size: PropSize {
    reference_height: 2.0,
    real_range: (1.5, 4.0),
    catalog_scale: (0.8, 1.4),
  },
  lean: 0.14,
  stalk_width: 0.02,
  leaves: 3,
  leaf_share: 0.2,
  leaf_width: 0.03,
  head_share: 0.17,
  head_width: 0.07,
  head_droop: 0.9,
  awned: false,
  colors: &[[0x8a, 0x9a, 0x4a], [0x7c, 0x8c, 0x44]],
  head: [0x6a, 0x4a, 0x2c],
  spread_share: 0.12,
};
