//! A clump of wheat: `wheat_a`.

use crate::prop::PropSize;

use super::stalks::StalkLook;

/// A clump of ripe wheat. Colours and the darker ear of `wheat_a` in
/// `renderer/models/props/index.js`, whose lean is 0.1. Wheat stands 0.6–1.5 m (modern
/// short-straw kinds to old landraces) with an ear of 8–12 cm; 1.0 m at the catalog's
/// 0.85–1.2 gives 0.85–1.2 m.
pub(super) const WHEAT_A: StalkLook = StalkLook {
  stalks: 12,
  size: PropSize {
    reference_height: 1.0,
    real_range: (0.6, 1.5),
    catalog_scale: (0.85, 1.2),
  },
  lean: 0.1,
  stalk_width: 0.012,
  leaves: 1,
  leaf_share: 0.25,
  leaf_width: 0.015,
  head_share: 0.11,
  head_width: 0.03,
  head_droop: 0.15,
  awned: true,
  colors: &[[0xd2, 0xb4, 0x55], [0xc4, 0xa5, 0x48], [0xdc, 0xc0, 0x66]],
  head: [0xb8, 0x8f, 0x36],
  spread_share: 0.15,
};
