//! A clump of reeds: `reed_a`.

use crate::prop::PropSize;

use super::stalk_look::StalkLook;

/// A clump of common reed (Phragmites australis), the reed of fens and river margins
/// that thatch is cut from: canes 2–4 m tall and 5–15 mm thick, jointed every 10–25 cm,
/// with two ranks of leaves 20–50 cm long and 1–3 cm wide on the upper two thirds (the
/// lower ones are shed, leaving the cane straw-coloured), and a soft purple-brown plume
/// of 20–40 cm that hangs to one side. 2.4 m at the catalog's 0.8–1.4 gives 1.9–3.4 m.
/// A cane is drawn 12 mm thick and in eight joints of 26 cm, at the upper end of the
/// real spacing, to keep a clump cheap. Colours and the 0.14 lean of `reed_a` in
/// `renderer/models/props/index.js`, whose reeds stood 1.5 m.
pub(super) const REED_A: StalkLook = StalkLook {
  stalks: 12,
  size: PropSize {
    reference_height: 2.4,
    real_range: (1.5, 4.0),
    catalog_scale: (0.8, 1.4),
  },
  foot: 0.28,
  lean: 0.14,
  bow: 1.2,
  stalk_width: 0.012,
  internodes: 8,
  leaves: 6,
  leaf_span: (0.3, 0.93),
  leaf_length: 0.42,
  leaf_width: 0.028,
  leaf_lean: 0.75,
  leaf_droop: 1.2,
  head_length: 0.32,
  head_width: 0.045,
  head_droop: 1.0,
  head_cards: 5,
  head_fan: 0.3,
  awns: 0,
  awn_length: 0.0,
  foot_color: [0xb9, 0xa8, 0x6a],
  top_color: [0x8a, 0x9a, 0x4a],
  leaf_color: [0x7c, 0x8c, 0x44],
  head_color: [0x6a, 0x4a, 0x2c],
};
