//! The colours of the trees. Each is three sRGB bytes, as the browser version's
//! palettes are written.

/// Bark of an oak or an ash. Same value as the default `bark` in
/// `renderer/models/props/broadleaf.js`.
pub(super) const BROADLEAF_BARK: [u8; 3] = [0x6b, 0x58, 0x46];

/// Bark of a rainforest tree. Same value as `jungle_a`'s bark in
/// `renderer/models/props/index.js`.
pub(super) const JUNGLE_BARK: [u8; 3] = [0x6a, 0x5a, 0x44];

/// Bark of an acacia. Same value as `acacia_a`'s bark in index.js.
pub(super) const ACACIA_BARK: [u8; 3] = [0x6b, 0x5a, 0x48];

/// Leaves of the oak. Same value as `broadleaf_a`'s crown in index.js.
pub(super) const OAK_LEAF: [u8; 3] = [0x5a, 0x9a, 0x42];

/// Leaves of the ash's lighter side. Same value as `broadleaf_b`'s first crown in
/// index.js.
pub(super) const ASH_LEAF: [u8; 3] = [0x63, 0xa0, 0x49];

/// Leaves of a rainforest tree. Same value as `jungle_a`'s first crown in index.js.
pub(super) const JUNGLE_LEAF: [u8; 3] = [0x3f, 0x8a, 0x34];

/// Leaves of an acacia. Same value as `acacia_a`'s first crown in index.js.
pub(super) const ACACIA_LEAF: [u8; 3] = [0x7f, 0x9a, 0x45];

/// Leaf green in deep shade, for the inside of a crown. Same value as `CORE_COLOR` in
/// `renderer/models/foliage.js`.
pub(super) const DEEP_SHADE: [u8; 3] = [0x3c, 0x5c, 0x34];

/// Bark of a conifer. Same value as the trunk in `renderer/models/props/conifer.js`.
pub(super) const CONIFER_BARK: [u8; 3] = [0x61, 0x4c, 0x3b];

/// Needles of the fir, lowest tier first. Same values as `conifer_a` in index.js.
pub(super) const FIR_NEEDLES: [[u8; 3]; 3] =
  [[0x2f, 0x5d, 0x3a], [0x35, 0x6a, 0x41], [0x3f, 0x7a, 0x4a]];

/// Needles of the spruce. Same values as `conifer_b` in index.js.
pub(super) const SPRUCE_NEEDLES: [[u8; 3]; 3] =
  [[0x27, 0x50, 0x3a], [0x2e, 0x5f, 0x44], [0x38, 0x70, 0x50]];

/// Needles of the snow-laden fir. Same values as `conifer_snow_a` in index.js, the
/// second repeated so every conifer has three.
pub(super) const SNOW_FIR_NEEDLES: [[u8; 3]; 3] =
  [[0x2c, 0x55, 0x40], [0x33, 0x61, 0x4a], [0x33, 0x61, 0x4a]];

/// Snow lying on a bough. Same value as `conifer_snow_a`'s `snow` in index.js.
pub(super) const SNOW: [u8; 3] = [0xe6, 0xee, 0xf0];

/// Trunk of a palm. Same value as the trunk in `renderer/models/props/palm.js`.
pub(super) const PALM_BARK: [u8; 3] = [0x7b, 0x63, 0x44];

/// The lighter fronds of a palm. Same value as the even fronds in palm.js.
pub(super) const PALM_FROND: [u8; 3] = [0x5d, 0x9a, 0x3a];

/// The darker fronds of a palm. Same value as the odd fronds in palm.js.
pub(super) const PALM_FROND_DARK: [u8; 3] = [0x4c, 0x84, 0x31];

/// Husk of a coconut: the trunk's brown, darker. No coconuts in the browser version.
pub(super) const COCONUT: [u8; 3] = [0x5a, 0x45, 0x2c];

/// Weathered wood of a dead tree. Same value as `bark` in
/// `renderer/models/props/dead-tree.js`.
pub(super) const DEAD_WOOD: [u8; 3] = [0x6e, 0x64, 0x57];

/// Bark of a fallen log or a stump. Same value as in
/// `renderer/models/props/deadwood.js`.
pub(super) const LOG_BARK: [u8; 3] = [0x5a, 0x46, 0x32];

/// Fresh-cut wood on a stump's top. Same value as the stump's top in deadwood.js.
pub(super) const CUT_WOOD: [u8; 3] = [0xb8, 0x9a, 0x6a];

/// The darker late wood of a growth ring: the cut wood, a quarter darker.
pub(super) const RING_WOOD: [u8; 3] = [0x8f, 0x74, 0x4c];

/// Moss on a log. Same value as the moss in deadwood.js.
pub(super) const MOSS: [u8; 3] = [0x5d, 0x7a, 0x3a];

/// Stem of a toadstool. Same value as the stems in deadwood.js.
pub(super) const TOADSTOOL_STEM: [u8; 3] = [0xe6, 0xdf, 0xcf];

/// Cap of the red toadstool. Same value as `toadstool_a` in index.js.
pub(super) const TOADSTOOL_RED: [u8; 3] = [0xb5, 0x48, 0x3a];

/// Cap of the tan toadstool. Same value as `toadstool_b` in index.js.
pub(super) const TOADSTOOL_TAN: [u8; 3] = [0xc9, 0xa8, 0x6a];
