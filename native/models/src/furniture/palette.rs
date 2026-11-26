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
