//! A beehive: a straw skep on a wooden stool.

use std::f64::consts::PI;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;

use crate::landmark::kit::{Kit, ROUND_SIDES};
use crate::landmark::palette::{POST_BROWN, STRAW, TIMBER};

/// Radius of the skep at its foot and its height, in metres: a 16 in skep, a bushel
/// of bees.
const SKEP: (f64, f64) = (0.2, 0.38);

/// How many coils of straw rope the skep is sewn from.
const COILS: usize = 11;

/// How far each coil swells beyond the joint between two, in metres.
const COIL: f64 = 0.012;

/// How many coils the skep is drawn in from far off.
const FAR_COILS: usize = 3;

/// The fewest pieces a coil's swell is drawn in: two, a step.
const STEP_CUTS: usize = 2;

/// How many pieces the swell of one coil is drawn in up close.
const COIL_CUTS: usize = 4;

/// Height of the stool's top, its side and its thickness, in metres: knee high,
/// clear of damp and mice.
const STOOL: (f64, f64, f64) = (0.5, 0.52, 0.04);

/// Side of the stool's legs, in metres.
const LEG: f64 = 0.06;

/// Colour seen in the skep's flight hole: darkness.
const HOLE: [u8; 3] = [0x1a, 0x14, 0x0c];

/// Builds the beehive, its flight hole to the south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let straw = Paint::new(STRAW, Surface::Thatch).mottled(0.08);
  let (radius, tall) = SKEP;
  let (top, side, thick) = STOOL;
  // A skep is a dome: steep at the foot, round over the crown.
  let dome = |share: f64| {
    (
      radius * (share * PI / 2.0).cos().powf(0.6),
      tall * (share * PI / 2.0).sin(),
    )
  };
  // Two cuts to a coil still show its swell as a step, whose upper face is what is
  // seen from above and catches the sky. A coil keeps its two cuts at every level but
  // the horizon, and from far off, where the skep is drawn in fewer coils, each swells
  // out the more, so that the steps' upper faces still come to as much of the dome:
  // a smooth dome is turned from the sky as a coiled skep is not.
  let cuts = if kit.is_horizon() {
    kit.bands(COIL_CUTS)
  } else {
    kit.bands(COIL_CUTS).max(STEP_CUTS)
  };
  let coils = if kit.is_close() { COILS } else { FAR_COILS };
  let coil_swell = COIL * real(COILS) / real(coils);
  let mut profile = Vec::new();

  for coil in 0..coils {
    for cut in 0..cuts {
      let share = (real(coil) + real(cut) / real(cuts)) / real(coils);
      let swell = if cuts > 1 {
        coil_swell * (PI * real(cut) / real(cuts)).sin()
      } else {
        0.0
      };
      let (out, up) = dome(share);

      profile.push((out + swell, up));
    }
  }

  profile.push((0.0, tall));
  kit.collide(Collider::rect(0.0, 0.0, side / 2.0, side / 2.0, top + tall));
  kit.add(
    &kit.turned(&profile, ROUND_SIDES * 2).moved(Vec3::Y * top),
    &straw,
    Shading::Soft,
  );
  kit.timber_at(
    [side, thick, side],
    Vec3::Y * (top - thick),
    &Paint::new(TIMBER, Surface::Wood),
  );

  if kit.is_horizon() {
    kit.boxed(
      [side * 0.7, top - thick, side * 0.7],
      Vec3::ZERO,
      &Paint::new(POST_BROWN, Surface::Wood),
    );

    return kit.finish();
  }

  for (east, south) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
    kit.timber_at(
      [LEG, top - thick, LEG],
      Vec3::new(east * (side / 2.0 - LEG), 0.0, south * (side / 2.0 - LEG)),
      &Paint::new(POST_BROWN, Surface::Wood),
    );
  }

  if kit.is_near() {
    kit.boxed(
      [0.07, 0.025, 0.02],
      Vec3::new(0.0, top + 0.005, radius),
      &Paint::new(HOLE, Surface::Plain),
    );
  }

  kit.finish()
}
