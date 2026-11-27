//! A clump of wheat: `wheat_a`.

use crate::prop::PropSize;

use super::stalk_look::StalkLook;

/// A clump of ripe bearded wheat of a medieval long-strawed landrace, such as rivet
/// wheat (Triticum turgidum), grown as much for its thatching straw as its grain: straw
/// 1.2–1.6 m where a modern short-straw wheat is 0.6–0.9 m, 3–4 mm thick with four
/// joints, three or four leaves of 20–35 cm that have dried and hang by harvest, and an
/// ear of 8–12 cm that nods when ripe, bearded with awns of 8–15 cm. 1.3 m at the
/// catalog's 0.85–1.2 gives 1.1–1.56 m. A straw is drawn 5 mm thick. Colours and the
/// 0.1 lean of `wheat_a` in `renderer/models/props/index.js`, whose wheat stood 1 m.
pub(super) const WHEAT_A: StalkLook = StalkLook {
  stalks: 14,
  size: PropSize {
    reference_height: 1.3,
    real_range: (0.6, 1.8),
    catalog_scale: (0.85, 1.2),
  },
  foot: 0.16,
  lean: 0.1,
  bow: 1.5,
  stalk_width: 0.005,
  internodes: 4,
  leaves: 3,
  leaf_span: (0.2, 0.8),
  leaf_length: 0.28,
  leaf_width: 0.012,
  leaf_lean: 0.9,
  leaf_droop: 1.6,
  head_length: 0.1,
  head_width: 0.016,
  head_droop: 0.9,
  head_cards: 2,
  head_fan: 0.0,
  awns: 6,
  awn_length: 0.11,
  foot_color: [0xc4, 0xa5, 0x48],
  top_color: [0xd2, 0xb4, 0x55],
  leaf_color: [0xdc, 0xc0, 0x66],
  head_color: [0xb8, 0x8f, 0x36],
};
