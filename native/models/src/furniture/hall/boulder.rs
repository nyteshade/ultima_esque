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
    fractured(lump(1.0, kit.lump_cuts(CUTS), LUMPS, SEED).roughened(Vec3::ZERO, CHIPS, SEED)),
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

/// How many flat faces the boulder is broken along: a fallen block parts along its
/// bedding and its joints, not into a pebble.
const FRACTURES: usize = 7;

/// How far in from the lump's surface each break lies, as shares of its radius, at the
/// least and at the most.
const FRACTURE_DEPTH: (f64, f64) = (0.12, 0.38);

/// The lump broken along flat faces: everything beyond each of a few planes is brought
/// back onto the plane, which leaves the sharp arrises and flat faces of split rock.
fn fractured(shape: crate::shape::Shape) -> crate::shape::Shape {
  let mut rng = world::rng::Mulberry32::new(SEED);
  let planes: Vec<(Vec3, f64)> = (0..FRACTURES)
    .map(|_| {
      let toward = Vec3::new(
        rng.next_f64() * 2.0 - 1.0,
        rng.next_f64(),
        rng.next_f64() * 2.0 - 1.0,
      )
      .unit_or(Vec3::Y);
      let depth = FRACTURE_DEPTH.0 + (FRACTURE_DEPTH.1 - FRACTURE_DEPTH.0) * rng.next_f64();

      (toward, 1.0 - depth)
    })
    .collect();

  shape.bent(|point| {
    planes.iter().fold(point, |at, &(toward, reach)| {
      let beyond = at.dot(toward) - reach;

      if beyond > 0.0 {
        at - toward * beyond
      } else {
        at
      }
    })
  })
}
