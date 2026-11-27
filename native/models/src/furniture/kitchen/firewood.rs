//! A stack of split firewood by a hearth.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use world::rng::Mulberry32;

use crate::math::{Frame, Vec3};
use crate::mesh::{Shading, Surface};
use crate::number::{index, real, whole};
use crate::shape::{Shape, block, lathe, quad_sheet};

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, mixed, pale_wood};

/// Width of the stack, in metres: an armful and a half.
const WIDTH: f64 = 0.9;

/// Length of a log, in metres: sixteen inches, cut to lie in a hearth.
const LOG: f64 = 0.4;

/// Height of the stack, in metres: knee height, a day's burning.
const HEIGHT: f64 = 0.55;

/// Radius of a log, in metres: split billets three to five inches through.
const RADIUS: f64 = 0.055;

/// How much a log's thickness varies from that, as a share.
const VARIES: f64 = 0.12;

/// How far a log may lie forward or back of its neighbours, in metres.
const STAGGER: f64 = 0.03;

/// Sides of a log up close.
const SIDES: usize = 10;

/// The fewest sides a log is given at any level: six, the fewest that still cover
/// nearly what a round log does from its end (a square set corner-on covers a quarter
/// less, and a stack is seen end-on).
const FEWEST_SIDES: usize = 6;

/// How far a log's pale cut end is set in from its bark, as a share of its radius.
const HEARTWOOD: f64 = 0.9;

/// How far a cut end stands out beyond the bark, in metres: a hair, so the end shows
/// pale.
const END_PROUD: f64 = 0.002;

/// The seed of the stack's unevenness. Any fixed number serves.
const SEED: u32 = 0x66_6972;

/// The room a stack of firewood takes.
pub(in crate::furniture) fn firewood_extent() -> Extent {
  Extent::floor(WIDTH, LOG + STAGGER * 2.0 + END_PROUD * 2.0, HEIGHT)
}

/// A stack of split logs lying with their cut ends to the south, each row bedded in
/// the hollows of the one below.
pub(in crate::furniture) fn firewood(kit: &mut Kit) {
  if !kit.shows(RADIUS * 2.0) {
    // Too far to tell the logs apart, a log's end narrower than the smallest thing
    // shown (and so on the horizon too): the stack as one mass of bark, less the hollows, with its two ends the
    // colour the cut faces and the bark round them blur to.
    let size = [WIDTH - RADIUS, HEIGHT - RADIUS / 2.0, LOG];
    let bark = dark_wood().on(Surface::Bark);
    let ends = kit.grained(
      &mixed(&pale_wood(), &bark, 1.0 - HEARTWOOD * HEARTWOOD),
      Vec3::Z,
    );
    let corner = Vec3::new(-size[0] / 2.0, 0.0, size[2] / 2.0 + END_PROUD);

    kit.solid(
      block(size[0], size[1], size[2]),
      &kit.grained(&bark, Vec3::Z),
      Shading::Flat,
    );
    kit.sheet(
      quad_sheet(corner, Vec3::X * size[0], Vec3::Y * size[1]),
      &ends,
      Shading::Flat,
    );
    kit.sheet(
      quad_sheet(
        corner - Vec3::Z * (size[2] + END_PROUD * 2.0),
        Vec3::Y * size[1],
        Vec3::X * size[0],
      ),
      &ends,
      Shading::Flat,
    );

    return;
  }

  let sides = kit.detail.sides(SIDES).max(FEWEST_SIDES);
  let mut rng = Mulberry32::new(SEED);
  let pitch = RADIUS * 2.0;
  // Rows bed into each other: the rise from row to row is that of stacked rounds.
  let rise = pitch * ROW_RISE;
  let rows = whole((HEIGHT - pitch) / rise) + 1;
  let lying = Frame::IDENTITY.turned_about(Vec3::X, FRAC_PI_2);

  for row in 0..rows {
    let shift = if row % 2 == 0 { 0.0 } else { RADIUS };
    let across = whole((WIDTH - shift * 2.0) / pitch);

    for log in 0..across {
      let radius =
        RADIUS * (1.0 - VARIES * rng.next_f64()) * as_round(sides) / as_round(FEWEST_SIDES);
      let x = -WIDTH / 2.0 + shift + pitch * (real(log) + 0.5);
      let y = RADIUS + rise * real(row) - (RADIUS - radius);
      let z = (rng.next_f64() * 2.0 - 1.0) * STAGGER - LOG / 2.0;
      let place = lying.moved(Vec3::new(x, y, z));

      kit.solid(
        lathe(&[(radius, 0.0), (radius, LOG)], sides).placed(&place),
        &kit.grained(&dark_wood().on(Surface::Bark), Vec3::Z),
        Shading::Soft,
      );

      // The pale cut face at each end: a flat patch a hair proud of the bark, the
      // same at every level, so the stack's ends keep their colour.
      for (up, turn) in [(LOG + END_PROUD, 1.0), (-END_PROUD, -1.0)] {
        let mut end = Shape::new();
        let middle = end.point(Vec3::Y * up);

        for side in 0..sides {
          let (sin, cos) = (TAU * turn * real(side) / real(sides)).sin_cos();

          end.point(Vec3::new(cos, 0.0, sin) * (radius * HEARTWOOD) + Vec3::Y * up);
        }

        for side in 0..sides {
          end.triangle(
            middle,
            middle + 1 + index((side + 1) % sides),
            middle + 1 + index(side),
          );
        }

        // The cut face shows the end of the grain, which runs along the log.
        kit.sheet(
          end.placed(&place),
          &kit.grained(&pale_wood(), Vec3::Z),
          Shading::Flat,
        );
      }
    }
  }
}

/// How far one row lies above the last, as a share of a log's thickness: the 0.87 of
/// rounds bedded in the hollows of the row below.
const ROW_RISE: f64 = 0.87;

/// How much wider across its corners a log of `sides` flat sides must be to cover, seen
/// from its end, what a round log of the same radius covers: the square root of the
/// circle's area over the polygon's. With it a stack covers the same at every level.
fn as_round(sides: usize) -> f64 {
  let turn = TAU / real(sides);

  (PI / (real(sides) / 2.0 * turn.sin())).sqrt()
}
