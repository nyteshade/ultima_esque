//! A round stone pillar.

use crate::math::Vec3;

use super::super::kit::Kit;
use super::super::palette::stone;
use super::super::piece_extent::PILLAR_BASE;

/// Height of the square plinth under the pillar and of the square slab over it, in
/// metres. Same value as the base and cap in `renderer/interiors/furniture/pillar.js`,
/// halved, the other half being the round mouldings.
const SLAB: f64 = 0.15;

/// Height of the round mouldings between slab and shaft, at foot and at head, in metres.
const MOULDING: f64 = 0.15;

/// Sides of the shaft up close: enough that a 0.4 m shaft's faces are a hand wide.
const SIDES: usize = 20;

/// Height of one drum of the shaft, in metres, about: pillars are built of drums a man
/// can lift into place with a hoist.
const DRUM: f64 = 0.8;

/// Depth and half-height of the joint cut between drums, in metres.
const JOINT: f64 = 0.012;

/// How much slimmer the shaft is at its top than at its foot, as a share: the gentle
/// taper every classical column has.
const TAPER: f64 = 0.08;

/// A pillar `height` metres tall whose shaft is `radius` metres at its foot: a square
/// plinth, a rounded base moulding, a shaft of drums that tapers a little, a flared
/// capital and a square slab that meets the ceiling.
pub(in crate::furniture) fn pillar(kit: &mut Kit, height: f64, radius: f64) {
  if kit.is_stand_in() {
    // A shaft of few sides, not a box: a box's flat face takes the sun as no round
    // shaft does, and would stand out a sixth too bright.
    kit.turned(
      &stone(),
      &[(radius, 0.0), (radius, height)],
      STAND_IN_SIDES,
      Vec3::ZERO,
    );

    return;
  }

  let wide = radius * PILLAR_BASE;
  let (foot, head) = (SLAB + MOULDING, height - SLAB - MOULDING);
  let slim = radius * (1.0 - TAPER);
  let mut profile = vec![(wide, SLAB)];

  profile.extend(BASE.map(|(out, up)| (radius + (wide - radius) * out, SLAB + MOULDING * up)));
  profile.push((radius, foot));

  if kit.shows(JOINT) && head > foot {
    let drums = crate::number::nearest((head - foot) / DRUM).max(1);

    for drum in 1..drums {
      let share = crate::number::real(drum) / crate::number::real(drums);
      let (at, out) = (
        foot + (head - foot) * share,
        radius + (slim - radius) * share,
      );

      profile.extend([(out, at - JOINT), (out - JOINT, at), (out, at + JOINT)]);
    }
  }

  profile.push((slim, head));
  profile.extend(CAPITAL.map(|(out, up)| (slim + (wide - slim) * out, head + MOULDING * up)));

  kit.worn(&stone(), [wide * 2.0, SLAB, wide * 2.0], Vec3::ZERO);
  kit.turned(&stone(), &profile, SIDES, Vec3::ZERO);
  kit.worn(
    &stone(),
    [wide * 2.0, SLAB, wide * 2.0],
    Vec3::Y * (height - SLAB),
  );
}

/// The base moulding's outline, from the plinth up to the shaft, as (share of the way
/// out from the shaft to the plinth's edge, share of the moulding's height): a broad
/// roll, a hollow and a small roll.
const BASE: [(f64, f64); 3] = [(1.0, 0.35), (0.27, 0.6), (0.4, 0.8)];

/// The capital's outline, from the shaft up to the slab, in the same shares: a necking
/// ring, a hollow and the flare out under the slab.
const CAPITAL: [(f64, f64); 3] = [(0.3, 0.25), (0.12, 0.4), (1.0, 1.0)];

/// Sides of the shaft that stands in for a pillar on the horizon.
const STAND_IN_SIDES: usize = 8;
