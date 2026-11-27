//! What sets one kind of grass tuft apart from another: `tuft_a`, `tuft_b`, `drytuft_a`.

use crate::prop::PropSize;

/// One kind of tuft. Lengths are in metres on a tuft of the reference height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct TuftLook {
  /// How many leaf blades it has at the stock quality.
  pub(super) blades: usize,
  /// Its size: the height is to the top of its seed heads.
  pub(super) size: PropSize,
  /// Length of its longest leaf, as a share of its height; the seed heads stand over
  /// the leaves.
  pub(super) blade_share: f64,
  /// Width of a blade at its root.
  pub(super) blade_width: f64,
  /// Radius of the patch of ground the blades root in.
  pub(super) foot: f64,
  /// The most a blade leans from upright at its root, in radians.
  pub(super) lean: f64,
  /// How much further a blade has turned by its tip, as a multiple of its lean: a soft
  /// leaf arches over, a stiff one hardly does.
  pub(super) droop: f64,
  /// How many flowering stems stand over the leaves.
  pub(super) culms: usize,
  /// Length of a seed head.
  pub(super) head_length: f64,
  /// Width of a seed head.
  pub(super) head_width: f64,
  /// Blade colours, used in turn, as sRGB bytes.
  pub(super) colors: &'static [[u8; 3]],
  /// Colour of the flowering stems and their heads, as sRGB bytes.
  pub(super) head: [u8; 3],
}

/// A tuft of meadow grass in flower, such as smooth meadow-grass (Poa pratensis) or red
/// fescue: leaves 15–30 cm long and 2–4 mm wide, flowering stems 30–70 cm with a head of
/// 5–10 cm. 0.4 m at the catalog's 0.7–1.5 gives 0.28–0.6 m. A blade is drawn 6 mm wide
/// and stands for the two or three leaves of one shoot. Colours and the 0.35 lean of
/// `tuft_a` in `renderer/models/props/index.js`.
pub(super) const TUFT_A: TuftLook = TuftLook {
  blades: 40,
  size: PropSize {
    reference_height: 0.4,
    real_range: (0.15, 0.8),
    catalog_scale: (0.7, 1.5),
  },
  blade_share: 0.72,
  blade_width: 0.006,
  foot: 0.05,
  lean: 0.5,
  droop: 1.6,
  culms: 6,
  head_length: 0.07,
  head_width: 0.014,
  colors: &[[0x7f, 0xae, 0x4c], [0x6c, 0x9a, 0x42]],
  head: [0xa9, 0xa0, 0x6a],
};

/// A tussock of rough grass, such as tufted hair-grass (Deschampsia cespitosa): a dense
/// mound of leaves 20–50 cm long and 2–5 mm wide, arching out all round, with flowering
/// stems to a metre. 0.55 m at the catalog's 0.7–1.5 gives 0.39–0.83 m. Colours and the
/// 0.45 lean of `tuft_b` in index.js, leaning further since a tussock's outer leaves lie
/// nearly flat.
pub(super) const TUFT_B: TuftLook = TuftLook {
  blades: 64,
  size: PropSize {
    reference_height: 0.55,
    real_range: (0.2, 1.0),
    catalog_scale: (0.7, 1.5),
  },
  blade_share: 0.75,
  blade_width: 0.007,
  foot: 0.1,
  lean: 0.75,
  droop: 1.5,
  culms: 8,
  head_length: 0.11,
  head_width: 0.03,
  colors: &[[0x8b, 0xb5, 0x56], [0x9b, 0xbf, 0x5e], [0x76, 0xa5, 0x48]],
  head: [0xb5, 0xa8, 0x72],
};

/// A bunch of dry steppe grass, such as feather grass (Stipa): stiff, rolled leaves
/// 20–60 cm long and a millimetre or two through, bleached to straw, with long-awned
/// heads on stems of 0.4–1.2 m. 0.6 m at the catalog's 0.6–1.5 gives 0.36–0.9 m. Its
/// blades are drawn 5 mm wide, stand straighter and bend less than green grass. Colours
/// of `drytuft_a` in index.js.
pub(super) const DRY_TUFT_A: TuftLook = TuftLook {
  blades: 56,
  size: PropSize {
    reference_height: 0.6,
    real_range: (0.2, 1.2),
    catalog_scale: (0.6, 1.5),
  },
  blade_share: 0.8,
  blade_width: 0.005,
  foot: 0.07,
  lean: 0.42,
  droop: 0.5,
  culms: 9,
  head_length: 0.14,
  head_width: 0.012,
  colors: &[[0xc9, 0xb5, 0x6a], [0xb8, 0xa2, 0x57], [0xd6, 0xc4, 0x7c]],
  head: [0xdc, 0xd0, 0x9a],
};
