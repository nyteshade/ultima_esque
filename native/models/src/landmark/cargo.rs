//! Barrels and crates: what waits on a quay or beside a stall.

use std::f64::consts::PI;

use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::number::real;
use crate::shape::{bevel_block, lathe, torus};

use super::kit::Kit;
use super::palette::IRON;

/// How many points a barrel's swelling side is drawn through up close.
const STAVE_BANDS: usize = 8;

/// How many sides a barrel has up close: one per stave of a small cask.
const STAVES: usize = 18;

/// How much wider a barrel is at its bilge than at its heads, as a share: a cask's
/// staves bow out by about a seventh.
const BILGE: f64 = 0.14;

/// Where a barrel's four hoops sit, as shares of its height.
const HOOPS: [f64; 4] = [0.08, 0.3, 0.7, 0.92];

/// Thickness of a hoop, as a radius in metres: inch-wide strap iron stood off the
/// staves.
const HOOP_THICKNESS: f64 = 0.012;

/// Sides of a hoop's section: flat strap iron, drawn square.
const HOOP_SIDES: usize = 4;

/// How far a crate's edges are planed off, in metres.
const CRATE_BEVEL: f64 = 0.012;

/// A barrel's radius at a share of its height: least at the heads, most at the bilge.
fn barrel_radius(head: f64, share: f64) -> f64 {
  head * (1.0 + BILGE * (PI * share).sin())
}

/// Adds a barrel standing on end with the middle of its foot at `base`: `head` metres
/// in radius at its ends and `height` tall.
pub(crate) fn barrel(kit: &mut Kit, base: Vec3, head: f64, height: f64, paint: &Paint) {
  let bands = kit.detail().bands(STAVE_BANDS);
  let profile: Vec<(f64, f64)> = (0..=bands)
    .map(|band| {
      let share = real(band) / real(bands);

      (barrel_radius(head, share), height * share)
    })
    .collect();

  kit.add(
    &lathe(&profile, kit.sides(STAVES)).moved(base),
    paint,
    Shading::Soft,
  );

  if kit.shows(HOOP_THICKNESS * 2.0) {
    for share in HOOPS {
      let hoop = torus(
        barrel_radius(head, share),
        HOOP_THICKNESS,
        kit.sides(STAVES),
        HOOP_SIDES,
      )
      .moved(base + Vec3::Y * (height * share));

      kit.add(&hoop, &Paint::new(IRON, Surface::Metal), Shading::Soft);
    }
  }
}

/// Adds a wooden crate `size` (width, height, depth) with the middle of its underside
/// at `base`, turned by `turn` radians.
pub(crate) fn crate_box(kit: &mut Kit, size: [f64; 3], base: Vec3, turn: f64, paint: &Paint) {
  if kit.is_close() {
    let frame = Frame::IDENTITY.turned_y(turn).moved(base);

    kit.add(
      &bevel_block(size[0], size[1], size[2], CRATE_BEVEL).placed(&frame),
      paint,
      Shading::Flat,
    );
  } else {
    kit.turned_box(size, base, turn, paint);
  }
}
