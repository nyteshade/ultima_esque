//! The colours landmarks and yard things share, each three sRGB bytes.

/// Weathered grey stone. Same value as the menhir's stone in
/// `renderer/models/landmarks/menhir.js`.
pub(crate) const GREY_STONE: [u8; 3] = [0x9a, 0x96, 0x8e];

/// Darker fieldstone. Same value as the ring stones in menhir.js.
pub(crate) const FIELD_STONE: [u8; 3] = [0x8f, 0x8b, 0x84];

/// Pale dressed stone. Same value as `stone` in `renderer/models/landmarks/shrine.js`.
pub(crate) const PALE_STONE: [u8; 3] = [0xd9, 0xd6, 0xcc];

/// Dressed stone of basins and daises. Same value as the dais in shrine.js and the
/// basin in `renderer/interiors/yard/fountain.js`.
pub(crate) const DAIS_STONE: [u8; 3] = [0xbd, 0xb9, 0xad];

/// Mossy stone. Same value as `mossy` in `renderer/models/landmarks/ruins.js`.
pub(crate) const MOSSY_STONE: [u8; 3] = [0x9a, 0xa0, 0x8a];

/// Lichen. Same value as the lichen in menhir.js.
pub(crate) const LICHEN: [u8; 3] = [0x8f, 0x9a, 0x6a];

/// Mid-brown timber. Same value as `timber` in `renderer/models/harbour.js`.
pub(crate) const TIMBER: [u8; 3] = [0x7a, 0x5c, 0x3c];

/// Dark timber. Same value as `dark` in harbour.js.
pub(crate) const DARK_TIMBER: [u8; 3] = [0x4f, 0x3a, 0x26];

/// Post brown. Same value as the signpost's post in `renderer/models/signpost.js`.
pub(crate) const POST_BROWN: [u8; 3] = [0x5d, 0x46, 0x30];

/// Rail brown. Same value as the rails in `renderer/interiors/yard/fence.js`.
pub(crate) const RAIL_BROWN: [u8; 3] = [0x6f, 0x54, 0x36];

/// Black iron. Same value as the lamp post in `renderer/interiors/yard/lamp.js`.
pub(crate) const IRON: [u8; 3] = [0x2f, 0x2d, 0x2b];

/// Hemp rope. Same value as the rope in harbour.js.
pub(crate) const ROPE: [u8; 3] = [0xb5, 0xa4, 0x7c];

/// Straw. Same value as `straw` in `renderer/models/scarecrow.js`.
pub(crate) const STRAW: [u8; 3] = [0xd2, 0xb4, 0x5a];

/// Undyed linen and sailcloth. Same value as the sails in `renderer/models/windmill.js`.
pub(crate) const LINEN: [u8; 3] = [0xe6, 0xdf, 0xcf];

/// Still water in a basin. Same value as the basin's water in fountain.js.
pub(crate) const WATER: [u8; 3] = [0x3f, 0x8f, 0xb0];

/// Tilled earth. Same value as the bed in `renderer/interiors/yard/plot.js`.
pub(crate) const EARTH: [u8; 3] = [0x5a, 0x46, 0x32];

/// Hedge green. Same value as the hedge's body in `renderer/interiors/yard/hedge.js`.
pub(crate) const HEDGE_GREEN: [u8; 3] = [0x3f, 0x6a, 0x34];

/// The leaf of a field hedgerow: the broadleaf trees' leaf (`OAK_LEAF`, 0x5a9a42) an
/// eighth darker, 0x4f873a. A laid and trimmed hedge stands in its own shade and its
/// leaves are older and dustier than a tree's, so it reads a little darker than the
/// trees round it, and never near black.
pub(crate) const HEDGE_LEAF: [u8; 3] = [0x4f, 0x87, 0x3a];

/// Blackthorn's leaf: the hedge's leaf moved a tenth toward blue and a tenth darker.
pub(crate) const HEDGE_LEAF_DARK: [u8; 3] = [0x45, 0x76, 0x3c];

/// Hazel's leaf: the hedge's leaf moved a tenth toward yellow and a tenth paler.
pub(crate) const HEDGE_LEAF_PALE: [u8; 3] = [0x5f, 0x93, 0x3c];

/// How far natural stone wanders in colour from place to place, as a share.
pub(crate) const STONE_MOTTLE: f64 = 0.08;

/// How much darker the underside of a rock is than its top, 0–1. Same value as the
/// `shade` of the rocks in `renderer/models/landmarks/cave.js`.
pub(crate) const ROCK_SHADE: f64 = 0.3;

/// Sacking: coarse undyed hemp or jute. Same value as the sacks in
/// `renderer/interiors/yard/cart.js`.
pub(crate) const SACKING: [u8; 3] = [0xc9, 0xb4, 0x8a];

/// Weathered oak boards. Same value as the cart's side boards in cart.js.
pub(crate) const BOARD_BROWN: [u8; 3] = [0x6a, 0x4e, 0x32];

/// Reed green: the leaves of reed and reedmace in summer.
pub(crate) const REED_GREEN: [u8; 3] = [0x6f, 0x8a, 0x3e];

/// Wet mud at a pond's edge, darker than tilled earth.
pub(crate) const MUD: [u8; 3] = [0x4a, 0x3d, 0x2e];

/// Cabbage green: the blue-green outer leaves of a cabbage or a leek.
pub(crate) const CABBAGE_GREEN: [u8; 3] = [0x5f, 0x86, 0x62];

/// Weathered wooden shingles: silver-grey oak. Lighter than `renderer/interiors/yard/well.js`'s
/// painted roof, as cleft shingles go after a few winters.
pub(crate) const SHINGLE: [u8; 3] = [0x8a, 0x7a, 0x66];

/// Peeled hazel or ash poles, seasoned grey-brown.
pub(crate) const POLE_BROWN: [u8; 3] = [0x8a, 0x73, 0x55];

/// Bean green: the fresh leaves of climbing beans and peas.
pub(crate) const BEAN_GREEN: [u8; 3] = [0x4f, 0x8a, 0x38];
