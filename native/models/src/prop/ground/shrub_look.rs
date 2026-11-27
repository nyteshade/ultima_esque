//! What sets one kind of shrub apart from another: `shrub_a` and `shrub_b`.

use crate::prop::PropSize;

/// One rounded mass of a shrub: where it stands and how wide it is, as shares of the
/// shrub's height, and the colour of its leaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Clump {
  /// Its middle, east of the shrub's, as a share of the height.
  pub(super) x: f64,
  /// Its middle, south of the shrub's, as a share of the height.
  pub(super) z: f64,
  /// Its radius on the ground, as a share of the height.
  pub(super) radius: f64,
  /// Leaf colour, as sRGB bytes.
  pub(super) color: [u8; 3],
}

/// One kind of shrub. Lengths are in metres on a shrub of the reference height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ShrubLook {
  /// Its size.
  pub(super) size: PropSize,
  /// Its clumps.
  pub(super) clumps: &'static [Clump],
  /// The share of its height that is bare stem under the leaves.
  pub(super) leg: f64,
  /// Stems rising from the ground under each clump.
  pub(super) stems: usize,
  /// Radius of a stem at the ground.
  pub(super) stem_radius: f64,
  /// Length and width of a leaf.
  pub(super) leaf: (f64, f64),
  /// Leaves in each cluster.
  pub(super) cluster: usize,
  /// Clusters to each square metre of a clump's outside, up close.
  pub(super) clusters_per_metre: f64,
  /// What dots the outside besides leaves (berries, flowers): its colour as sRGB
  /// bytes, how many to a square metre up close, and the size of each.
  pub(super) dots: ([u8; 3], f64, f64),
  /// Colour of the bark, as sRGB bytes.
  pub(super) bark: [u8; 3],
  /// Size of the one smooth skin a clump is from far off, as a share of the clump's.
  /// The leafy shell is ragged, and a skin this much inside its outermost leaves covers
  /// what the leaves and the gaps between them do: measured for each kind against its
  /// leaves seen from the south, the east and above, since it follows from how closely
  /// the kind's leaves close its outline.
  pub(super) far_share: f64,
  /// How bright the top of that skin is against its flank: measured for each kind
  /// against its leaves seen from above, where the dark inside shows between them.
  pub(super) far_top_tone: f64,
  /// How far below its middle that skin reaches, as a share of the head's half-height:
  /// measured for each kind against its leaves seen from the south and the east, since
  /// it follows from how low the kind's leaves hang over its bare stems.
  pub(super) far_underside: f64,
}

/// A hawthorn (Crataegus monogyna) kept low by browsing, as it grows on common
/// pasture: several grey-brown stems from one stool, forking into a dense round head of
/// twigs, with small lobed leaves of 2–4 cm in clusters on short spurs and red haws in
/// autumn. Browsed hawthorn stands 0.7–2 m; 1.3 m at the catalog's 0.6–1.5 gives
/// 0.78–1.95 m. A leaf is drawn 4.5 cm long, standing for a spur's two or three. Colour
/// of `shrub_a` in `renderer/models/props/index.js`, whose single crown was 1.6 m
/// across and 1.1 m high.
pub(super) const SHRUB_A: ShrubLook = ShrubLook {
  size: PropSize {
    reference_height: 1.3,
    real_range: (0.7, 2.0),
    catalog_scale: (0.6, 1.5),
  },
  clumps: &[Clump {
    x: 0.0,
    z: 0.0,
    radius: 0.62,
    color: [0x62, 0x90, 0x4a],
  }],
  leg: 0.16,
  stems: 6,
  stem_radius: 0.022,
  leaf: (0.045, 0.036),
  cluster: 5,
  clusters_per_metre: 260.0,
  dots: ([0xb0, 0x2a, 0x22], 40.0, 0.018),
  bark: [0x5a, 0x4e, 0x42],
  far_share: 0.97,
  far_top_tone: 0.9,
  far_underside: 0.75,
};

/// Common gorse (Ulex europaeus), the furze of heath and rough grazing: low mounds
/// that merge as they spread, each a mass of green spiny shoots (its leaves are spines
/// of 1–3 cm) on woody stems that are bare and brown below, dotted with yellow pea
/// flowers of 1.5–2 cm in every month. Gorse stands 0.6–2.5 m; 1.2 m at the catalog's
/// 0.5–1.5 gives 0.6–1.8 m. A spine is drawn 4.5 cm long and 12 mm wide, standing for a
/// shoot's tuft of them. Colours and layout of `shrub_b` in index.js (offsets of
/// -0.35/0, 0.35/0.2 and 0.05/-0.4 m and radii of 0.6, 0.5 and 0.45 m for a shrub
/// about 0.85 m high, here as shares of the height and drawn in a little).
pub(super) const SHRUB_B: ShrubLook = ShrubLook {
  size: PropSize {
    reference_height: 1.2,
    real_range: (0.5, 2.5),
    catalog_scale: (0.5, 1.5),
  },
  clumps: &[
    Clump {
      x: -0.35,
      z: 0.0,
      radius: 0.55,
      color: [0x74, 0x94, 0x4a],
    },
    Clump {
      x: 0.35,
      z: 0.2,
      radius: 0.47,
      color: [0x62, 0x85, 0x43],
    },
    Clump {
      x: 0.05,
      z: -0.4,
      radius: 0.42,
      color: [0x80, 0x99, 0x4e],
    },
  ],
  leg: 0.08,
  stems: 4,
  stem_radius: 0.015,
  leaf: (0.045, 0.012),
  cluster: 7,
  clusters_per_metre: 230.0,
  dots: ([0xf0, 0xc8, 0x1e], 90.0, 0.02),
  bark: [0x4a, 0x3a, 0x28],
  far_share: 0.9,
  far_top_tone: 0.75,
  far_underside: 1.0,
};
