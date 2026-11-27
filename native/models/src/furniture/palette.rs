//! The paints furniture is finished in.

use crate::mesh::{Paint, Surface};

/// Colour of light sawn wood. Same value as `WOOD` in
/// `renderer/interiors/furniture/common.js`.
const WOOD: [u8; 3] = [0x7a, 0x5a, 0x3a];

/// Colour of dark, old wood. Same value as `DARK_WOOD` in common.js.
const DARK_WOOD: [u8; 3] = [0x4f, 0x3a, 0x26];

/// Colour of worked stone. Same value as `STONE` in common.js.
const STONE: [u8; 3] = [0x9a, 0x95, 0x8b];

/// Colour of black ironwork. Same value as the brazier in
/// `renderer/interiors/furniture/brazier.js`.
const IRON: [u8; 3] = [0x2f, 0x2d, 0x2b];

/// Colour of a flame's body. Same value as the flame in brazier.js.
const FLAME: [u8; 3] = [0xff, 0xb0, 0x4a];

/// Colour of a flame's hot heart. Same value as the inner flame in
/// `renderer/interiors/furniture/sconce.js`.
const FLAME_HEART: [u8; 3] = [0xff, 0xf0, 0xb0];

/// Colour of undyed linen. Same value as the pillow in
/// `renderer/interiors/furniture/bed.js`.
const LINEN: [u8; 3] = [0xe6, 0xdf, 0xcf];

/// Colour of straw and hay. Same value as `straw` in `renderer/models/scarecrow.js`.
const STRAW: [u8; 3] = [0xd2, 0xb4, 0x5a];

/// Colour of gilding and brass. Same value as the throne in
/// `renderer/interiors/furniture/throne.js`.
const GOLD: [u8; 3] = [0xb8, 0x97, 0x3e];

/// How far the colour of wood and stone wanders along a piece, as a share: enough that
/// two planks side by side are not one flat colour.
const GRAIN: f64 = 0.05;

/// How much darker the underside of a stone piece is than its top, 0–1. Same value as
/// the `shade` of the boulder in `renderer/interiors/furniture/boulder.js`.
const STONE_SHADE: f64 = 0.3;

/// Light sawn wood.
pub(super) fn wood() -> Paint {
  Paint::new(WOOD, Surface::Wood).mottled(GRAIN)
}

/// Dark, old wood.
pub(super) fn dark_wood() -> Paint {
  Paint::new(DARK_WOOD, Surface::Wood).mottled(GRAIN)
}

/// Worked stone.
pub(super) fn stone() -> Paint {
  Paint::new(STONE, Surface::Stone)
    .mottled(GRAIN)
    .shaded(STONE_SHADE)
}

/// Black ironwork.
pub(super) fn iron() -> Paint {
  Paint::new(IRON, Surface::Metal)
}

/// Gilding and brass.
pub(super) fn gold() -> Paint {
  Paint::new(GOLD, Surface::Metal)
}

/// A flame's body.
pub(super) fn flame() -> Paint {
  Paint::new(FLAME, Surface::Glow)
}

/// A flame's hot heart.
pub(super) fn flame_heart() -> Paint {
  Paint::new(FLAME_HEART, Surface::Glow)
}

/// Undyed linen.
pub(super) fn linen() -> Paint {
  Paint::new(LINEN, Surface::Cloth)
}

/// Straw and hay.
pub(super) fn straw() -> Paint {
  Paint::new(STRAW, Surface::Thatch).mottled(GRAIN * 2.0)
}

/// Dyed cloth of a given colour (three sRGB bytes).
pub(super) fn cloth(color: [u8; 3]) -> Paint {
  Paint::new(color, Surface::Cloth)
}

/// A plain painted or glazed thing of a given colour: pottery, bone, wax.
pub(super) fn plain(color: [u8; 3]) -> Paint {
  Paint::new(color, Surface::Plain)
}

/// Stone of a given colour.
pub(super) fn stone_of(color: [u8; 3]) -> Paint {
  Paint::new(color, Surface::Stone)
    .mottled(GRAIN)
    .shaded(STONE_SHADE)
}

/// Wood of a given colour.
pub(super) fn wood_of(color: [u8; 3]) -> Paint {
  Paint::new(color, Surface::Wood).mottled(GRAIN)
}

/// Colour of pewter and tin: the grey of a tavern's mugs and a chapel's basin.
const PEWTER: [u8; 3] = [0x8e, 0x90, 0x92];

/// Colour of hemp rope.
const HEMP: [u8; 3] = [0xb5, 0x9f, 0x72];

/// Colour of unglazed earthenware: the red-brown of a fired clay pot.
const EARTHENWARE: [u8; 3] = [0xa2, 0x5f, 0x3c];

/// Colour of still water in a pail or a trough, seen from above indoors.
const WATER: [u8; 3] = [0x3d, 0x55, 0x5c];

/// Colour of pale new-sawn wood: pine, ash, a scrubbed table top.
const PALE_WOOD: [u8; 3] = [0xa8, 0x8a, 0x5e];

/// Pewter and tin.
pub(super) fn pewter() -> Paint {
  Paint::new(PEWTER, Surface::Metal)
}

/// Hemp rope.
pub(super) fn rope() -> Paint {
  Paint::new(HEMP, Surface::Cloth)
}

/// Unglazed earthenware.
pub(super) fn earthenware() -> Paint {
  Paint::new(EARTHENWARE, Surface::Plain).mottled(GRAIN)
}

/// Still water.
pub(super) fn water() -> Paint {
  Paint::new(WATER, Surface::Water)
}

/// Pale new-sawn or scrubbed wood.
pub(super) fn pale_wood() -> Paint {
  Paint::new(PALE_WOOD, Surface::Wood).mottled(GRAIN)
}

/// Colour of tanned leather: saddles, bellows, straps.
const LEATHER: [u8; 3] = [0x6b, 0x44, 0x2a];

/// Colour of soot and charcoal.
const SOOT: [u8; 3] = [0x1c, 0x1a, 0x18];

/// Colour of glowing embers. Same value as the embers in
/// `renderer/interiors/furniture/hearth.js`.
const EMBER: [u8; 3] = [0xff, 0x5a, 0x1e];

/// Colour of worked steel. Same value as the spear heads in
/// `renderer/interiors/furniture/rack.js`.
const STEEL: [u8; 3] = [0xb9, 0xbc, 0xc2];

/// Tanned leather.
pub(super) fn leather() -> Paint {
  Paint::new(LEATHER, Surface::Cloth).mottled(GRAIN)
}

/// Soot and charcoal.
pub(super) fn soot() -> Paint {
  Paint::new(SOOT, Surface::Stone)
}

/// Glowing embers.
pub(super) fn ember() -> Paint {
  Paint::new(EMBER, Surface::Glow)
}

/// Bright worked steel: a blade, a hammer's face.
pub(super) fn steel() -> Paint {
  Paint::new(STEEL, Surface::Metal)
}

/// Colour of sacking: unbleached hemp.
const SACKING: [u8; 3] = [0xb5, 0xa4, 0x7c];

/// How far the colour of sacking wanders: a coarse weave.
const SACKING_MOTTLE: f64 = 0.08;

/// Hemp sacking.
pub(super) fn sacking() -> Paint {
  Paint::new(SACKING, Surface::Cloth).mottled(SACKING_MOTTLE)
}

/// The paint a mixture of two shows as from too far to tell them apart: `share` of
/// `other` (0–1) and the rest `paint`, mixed in linear light, on `paint`'s surface.
/// What a coarser level paints the one part that stands for both.
pub(super) fn mixed(paint: &Paint, other: &Paint, share: f64) -> Paint {
  let share = share.clamp(0.0, 1.0);
  let blend = |own: f64, theirs: f64| own + (theirs - own) * share;

  Paint {
    color: [
      blend(paint.color[0], other.color[0]),
      blend(paint.color[1], other.color[1]),
      blend(paint.color[2], other.color[2]),
    ],
    ..*paint
  }
}
