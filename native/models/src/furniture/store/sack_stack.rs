//! A stack of full sacks.

use crate::math::Vec3;
use crate::number::real;

use super::super::extent::Extent;
use crate::shape::lump;

use super::super::fit::fitted;
use super::super::form::rounded;
use super::super::kit::Kit;
use super::super::palette::sacking;
use super::super::piece::Piece;

/// A full sack lying down: half its length, half its width and half its height, in
/// metres. A four-bushel sack of wheat settles to about 0.95 by 0.5 by 0.28 m.
const SACK: (f64, f64, f64) = (0.47, 0.25, 0.14);

/// How much thinner a sack is at its two ends than in its middle.
const END_SHARE: f64 = 0.75;

/// Sides of a sack's section up close.
const SIDES: usize = 14;

/// How many steps round each end of a sack off.
const ENDS: usize = 3;

/// The fewest sides a sack's section must have to be built as a rounded body: with
/// fewer it covers a quarter less than a round one, and a block serves better.
const ROUND_FROM: usize = 6;

/// How many sacks lie side by side on the floor.
const ACROSS: usize = 3;

/// How far a sack beds down into the hollow between the two below it, as a share of
/// its height.
const BEDDED: f64 = 0.2;

/// The room a stack of sacks takes.
pub(in crate::furniture) fn sack_stack_extent() -> Extent {
  Extent::floor(
    SACK.1 * 2.0 * 3.0,
    SACK.0 * 2.0,
    SACK.2 * 2.0 * (3.0 - BEDDED * 2.0),
  )
}

/// A stack of six full sacks lying with their ends to the south: three on the floor,
/// two bedded on them and one on top.
pub(in crate::furniture) fn sack_stack(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &sacking());

    return;
  }

  let rise = SACK.2 * 2.0 * (1.0 - BEDDED);

  for row in 0..ACROSS {
    let count = ACROSS - row;

    for sack in 0..count {
      let x = SACK.1 * 2.0 * (real(sack) - real(count - 1) / 2.0);
      let middle = Vec3::new(x, SACK.2 + rise * real(row), 0.0);
      // The rounded ends stand out by the lesser half-measure of the end stations.
      let reach = Vec3::Z * (SACK.0 - SACK.2 * END_SHARE);
      let end = (SACK.1 * END_SHARE, SACK.2 * END_SHARE);

      if kit.fair_sides(SIDES) < ROUND_FROM {
        // Too far for a sack's shape: a rounded lump of a few faces filling its room.
        kit.solid(
          fitted(
            lump(1.0, FAR_CUTS, 0.0, 0),
            middle - Vec3::new(SACK.1, SACK.2, SACK.0),
            middle + Vec3::new(SACK.1, SACK.2, SACK.0),
          ),
          &sacking(),
          crate::mesh::Shading::Round,
        );

        continue;
      }

      kit.body(
        &sacking(),
        &rounded(
          &[
            (middle - reach, end.0, end.1),
            (middle, SACK.1, SACK.2),
            (middle + reach, end.0, end.1),
          ],
          Vec3::X,
          Vec3::Y,
          ENDS,
        ),
        SIDES,
      );
    }
  }
}

/// How many times the lump that stands in for a sack from far off is cut finer: once,
/// eighty faces.
const FAR_CUTS: u32 = 1;
