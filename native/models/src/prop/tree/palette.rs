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

/// Leaves of the oak. Same value as `broadleaf_a`'s crown in index.js. A field
/// hedgerow's tree is a broadleaf too, and takes this leaf.
pub(crate) const OAK_LEAF: [u8; 3] = [0x5a, 0x9a, 0x42];

/// The youngest leaves of the oak, at the ends of its shoots: the mature leaf's green
/// moved a third of the way to yellow, as new growth is until it hardens.
pub(super) const OAK_LEAF_YOUNG: [u8; 3] = [0x7c, 0xae, 0x48];

/// Bark of an ash: pale grey with a green cast, which is how an ash is told in winter.
pub(super) const ASH_BARK: [u8; 3] = [0x7c, 0x79, 0x6c];

/// The youngest leaves of the ash: its leaf's green moved a third of the way to yellow.
pub(super) const ASH_LEAF_YOUNG: [u8; 3] = [0x84, 0xb4, 0x50];

/// The youngest leaves of a rainforest tree. Many flush pale or bronze; this is the
/// leaf's green moved a third of the way to yellow.
pub(super) const JUNGLE_LEAF_YOUNG: [u8; 3] = [0x68, 0xa2, 0x3c];

/// The youngest leaves of an acacia: its leaf's grey-green, a little yellower.
pub(super) const ACACIA_LEAF_YOUNG: [u8; 3] = [0x96, 0xa8, 0x4c];

/// Leaves of the ash's lighter side. Same value as `broadleaf_b`'s first crown in
/// index.js.
pub(super) const ASH_LEAF: [u8; 3] = [0x63, 0xa0, 0x49];

/// Leaves of a rainforest tree. Same value as `jungle_a`'s first crown in index.js.
pub(super) const JUNGLE_LEAF: [u8; 3] = [0x3f, 0x8a, 0x34];

/// Leaves of an acacia. Same value as `acacia_a`'s first crown in index.js.
pub(super) const ACACIA_LEAF: [u8; 3] = [0x7f, 0x9a, 0x45];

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

/// A dead frond of a palm, hanging against the trunk: straw gone grey-brown.
pub(super) const PALM_FROND_DEAD: [u8; 3] = [0x8a, 0x76, 0x4e];

/// The fibre and old leaf bases that wrap the top of a palm's trunk: the trunk's
/// brown, darker.
pub(super) const PALM_FIBRE: [u8; 3] = [0x5e, 0x4a, 0x30];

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

/// The inside of a rotted hollow: wood gone to dark, damp punk, a third as bright as
/// the bark round it.
pub(super) const HOLLOW_WOOD: [u8; 3] = [0x2a, 0x20, 0x17];

/// Moss on a log. Same value as the moss in deadwood.js.
pub(super) const MOSS: [u8; 3] = [0x5d, 0x7a, 0x3a];

/// Stem of a toadstool. Same value as the stems in deadwood.js.
pub(super) const TOADSTOOL_STEM: [u8; 3] = [0xe6, 0xdf, 0xcf];

/// Cap of the red toadstool. Same value as `toadstool_a` in index.js.
pub(super) const TOADSTOOL_RED: [u8; 3] = [0xb5, 0x48, 0x3a];

/// The scales on a parasol mushroom's cap and the boss at its middle: the cap's tan,
/// much darker, as the torn veil's remains are.
pub(super) const TOADSTOOL_SCALE: [u8; 3] = [0x6e, 0x4e, 0x30];

/// Cap of the tan toadstool. Same value as `toadstool_b` in index.js.
pub(super) const TOADSTOOL_TAN: [u8; 3] = [0xc9, 0xa8, 0x6a];
