//! A fallen boulder.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::lump;

use super::super::fit::fitted;
use super::super::kit::Kit;
use super::super::palette::stone_of;
use super::super::piece::Piece;

/// Colour of cave rock. Same value as the boulder in
/// `renderer/interiors/furniture/boulder.js`.
const ROCK: [u8; 3] = [0x67, 0x62, 0x5b];

/// How many times the boulder's ball is cut finer up close: 1,280 faces.
const CUTS: u32 = 3;

/// How lumpy the boulder is, as a share of its radius. Same value as `rough` in
/// boulder.js.
const LUMPS: f64 = 0.25;

/// How fine chips roughen the boulder's faces, as a share of its size.
const CHIPS: f64 = 0.02;

/// The seed the boulder's shape comes from. Any fixed number serves.
const SEED: u32 = 2024;

/// How much of the boulder's height is sunk in the floor, as a share: a fallen rock
/// beds itself in.
const SUNK: f64 = 0.22;

/// A fallen boulder: a faceted lump filling the room it is given, bedded in the floor.
pub(in crate::furniture) fn boulder(kit: &mut Kit, piece: &Piece) {
  let extent = piece.extent();
  let rock = stone_of(ROCK);

  if kit.is_stand_in() {
    kit.stand_in(piece, &rock);

    return;
  }

  let shape = fitted(
    lump(1.0, kit.detail.cuts(CUTS), LUMPS, SEED).roughened(Vec3::ZERO, CHIPS, SEED),
    Vec3::new(
      -extent.half_width,
      -extent.height * SUNK,
      -extent.half_depth,
    ),
    Vec3::new(extent.half_width, extent.height, extent.half_depth),
  )
  // What is below the floor is pressed flat onto it, which closes the boulder's foot.
  .bent(|point| Vec3::new(point.x, point.y.max(0.0), point.z));

  kit.solid(shape, &rock, Shading::Flat);
}
