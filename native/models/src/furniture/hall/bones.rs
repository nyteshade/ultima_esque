//! A scatter of old bones.

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::{lump, tube};

use super::super::fit::fitted;
use super::super::kit::Kit;
use super::super::palette::plain;
use super::super::piece::Piece;

/// Colour of old bone. Same value as `pale` in `renderer/interiors/furniture/bones.js`.
const BONE: [u8; 3] = [0xd9, 0xd2, 0xbd];

/// Colour of a skull's eye sockets.
const SOCKET: [u8; 3] = [0x2a, 0x24, 0x1e];

/// The skull: width, height and length, in metres. A skull is about 15 by 20 cm.
const SKULL: [f64; 3] = [0.15, 0.17, 0.2];

/// Where each long bone lies: metres east and south of the middle, and its turn in
/// radians. The places of `scatter` in bones.js drawn in by a fifth, so the bones keep
/// inside the half-metre the scatter is given; the turns are the same.
const LONG_BONES: [(f64, f64, f64); 4] = [
  (0.24, 0.08, 0.4),
  (-0.2, 0.24, 1.9),
  (0.04, -0.24, 2.7),
  (-0.28, -0.12, 0.9),
];

/// Length of a long bone, in metres. Same value as in bones.js: a thigh bone.
const BONE_LENGTH: f64 = 0.42;

/// Radius of a long bone's shaft, in metres. Same value as in bones.js.
const SHAFT: f64 = 0.016;

/// Radius of the knob at each end of a long bone, in metres.
const KNOB: f64 = 0.03;

/// Sides of a bone up close.
const SIDES: usize = 6;

/// How many ribs lie in the scatter.
const RIBS: usize = 5;

/// Radius of a rib's curve, in metres.
const RIB_CURVE: f64 = 0.12;

/// Radius of a rib's bone, in metres.
const RIB: f64 = 0.008;

/// How many pieces a rib's curve is cut into up close.
const RIB_BANDS: usize = 6;

/// A scatter of bones on the floor: a skull, four long bones and a few ribs.
pub(in crate::furniture) fn bones(kit: &mut Kit, _piece: &Piece) {
  let bone = plain(BONE);

  if kit.is_stand_in() || !kit.shows(BONE_LENGTH / 2.0) {
    kit.block(&bone, SKULL, Vec3::ZERO);

    return;
  }

  let skull = fitted(
    lump(1.0, kit.detail.cuts(SKULL_CUTS), SKULL_LUMPS, SKULL_SEED),
    Vec3::new(-SKULL[0] / 2.0, 0.0, -SKULL[2] / 2.0),
    Vec3::new(SKULL[0] / 2.0, SKULL[1], SKULL[2] / 2.0),
  );

  kit.solid(skull, &bone, Shading::Round);

  if kit.shows(SOCKET_SIZE) {
    for side in [-1.0, 1.0] {
      kit.block(
        &plain(SOCKET),
        [SOCKET_SIZE, SOCKET_SIZE, SOCKET_SIZE],
        Vec3::new(
          side * SKULL[0] * SOCKETS_AT.0,
          SKULL[1] * SOCKETS_AT.1,
          SKULL[2] / 2.0 - SOCKET_SIZE * SOCKET_SUNK,
        ),
      );
    }
  }

  for (x, z, turn) in LONG_BONES {
    let along = Vec3::X.turned_y(turn) * (BONE_LENGTH / 2.0);
    let middle = Vec3::new(x, KNOB, z);
    let path =
      LONG_BONE.map(|(share, knob)| (middle + along * share, SHAFT + (KNOB - SHAFT) * knob));

    kit.solid(tube(&path, kit.fair_sides(SIDES)), &bone, Shading::Soft);
  }

  if kit.shows(RIB_CURVE) {
    let bands = kit.detail.bands(RIB_BANDS).max(2);

    for rib in 0..RIBS {
      let z = RIBS_AT.1 + RIB_GAP * crate::number::real(rib);
      let path: Vec<(Vec3, f64)> = (0..=bands)
        .map(|at| {
          let angle = std::f64::consts::PI * crate::number::real(at) / crate::number::real(bands);

          (
            Vec3::new(
              RIBS_AT.0 + RIB_CURVE * angle.cos(),
              RIB + RIB_CURVE * RIB_ARCH * angle.sin(),
              z,
            ),
            RIB,
          )
        })
        .collect();

      kit.solid(tube(&path, RIB_SIDES), &bone, Shading::Soft);
    }
  }
}

/// How lumpy a skull is, as a share of its size: brow and cheek.
const SKULL_LUMPS: f64 = 0.15;

/// The seed the skull's lumps come from. Any fixed number serves.
const SKULL_SEED: u32 = 13;

/// Size of an eye socket, in metres.
const SOCKET_SIZE: f64 = 0.035;

/// Where the first rib lies: metres east and south of the middle.
const RIBS_AT: (f64, f64) = (0.2, -0.38);

/// The gap between ribs, in metres.
const RIB_GAP: f64 = 0.05;

/// How high a rib arches off the floor, as a share of its curve's radius: they have
/// fallen half flat.
const RIB_ARCH: f64 = 0.6;

/// Sides of a rib's cross-section.
const RIB_SIDES: usize = 4;

/// Where the eye sockets are on the skull: how far to each side of its middle, as a
/// share of its width, and how high, as a share of its height.
const SOCKETS_AT: (f64, f64) = (0.22, 0.4);

/// How much of a socket's size is sunk into the skull's face.
const SOCKET_SUNK: f64 = 0.75;

/// A long bone's outline along its length: where along it (-1 and 1 are its ends), and
/// how far its thickness has swelled from the shaft's (0) to the knob's (1).
const LONG_BONE: [(f64, f64); 6] = [
  (-1.0, 0.3),
  (-0.92, 1.0),
  (-0.75, 0.0),
  (0.75, 0.0),
  (0.92, 1.0),
  (1.0, 0.3),
];

/// How many times the skull's ball is cut finer up close.
const SKULL_CUTS: u32 = 2;
