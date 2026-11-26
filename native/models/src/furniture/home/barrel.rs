//! A barrel standing on end.

use std::f64::consts::FRAC_PI_2;

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::shape::{lathe, torus};

use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, wood};
use super::super::piece::Piece;
use super::super::piece_extent::{BARREL_HEIGHT, BARREL_RADIUS};

/// How many staves a barrel has: a barrique has about thirty; eighteen broad ones read
/// as staves at arm's length and keep each face flat.
const STAVES: usize = 18;

/// How proud of the bilge a bung or a hoop may stand, in metres, kept inside the room
/// the barrel is given.
const PROUD: f64 = 0.012;

/// Radius of the barrel at its widest, in metres: the room it is given less what stands
/// proud of it.
const BILGE: f64 = BARREL_RADIUS - PROUD;

/// Radius of the barrel at its two ends, as a share of the bilge: a barrique's head is
/// about five sixths of its bilge.
const HEAD_SHARE: f64 = 0.84;

/// How far the heads are set in from the ends of the staves, in metres: the chime.
const CHIME: f64 = 0.03;

/// Thickness of a stave, in metres: an inch of oak.
const STAVE: f64 = 0.025;

/// How many bands the bulge is cut into from end to end, up close.
const BANDS: usize = 8;

/// Where the four hoops sit, as shares of the barrel's height: a head hoop and a
/// quarter hoop at each end.
const HOOPS: [f64; 4] = [0.07, 0.24, 0.76, 0.93];

/// Half the width of a hoop, in metres: an inch-and-a-half iron band.
const HOOP_HALF_WIDTH: f64 = 0.018;

/// Sides of a hoop's cross-section.
const HOOP_SIDES: usize = 4;

/// Radius of the bung, in metres: a two-inch hole stopped with a wooden plug.
const BUNG_RADIUS: f64 = 0.025;

/// Sides of the bung up close.
const BUNG_SIDES: usize = 8;

/// The barrel's radius at a share of its height: widest in the middle, drawing in to the
/// heads along a parabola, as a cooper's staves do.
fn radius_at(share: f64) -> f64 {
  let from_middle = share * 2.0 - 1.0;

  BILGE * (1.0 - (1.0 - HEAD_SHARE) * from_middle * from_middle)
}

/// A barrel standing on end, [`BARREL_HEIGHT`] tall, with bulging staves, set-in heads,
/// four iron hoops and a bung.
pub(in crate::furniture) fn barrel(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let bands = kit.detail.bands(BANDS);
  let head = radius_at(0.0) - STAVE;
  let mut profile = vec![(0.0, CHIME), (head, CHIME), (head, 0.0)];

  for band in 0..=bands {
    let share = crate::number::real(band) / crate::number::real(bands);

    profile.push((radius_at(share), BARREL_HEIGHT * share));
  }

  profile.extend([
    (head, BARREL_HEIGHT),
    (head, BARREL_HEIGHT - CHIME),
    (0.0, BARREL_HEIGHT - CHIME),
  ]);
  // Flat faces: each side of the lathe is one stave.
  kit.solid(
    lathe(&profile, kit.detail.sides(STAVES)),
    &wood(),
    Shading::Flat,
  );

  if kit.shows(HOOP_HALF_WIDTH * 2.0) {
    for share in HOOPS {
      let hoop = torus(
        radius_at(share),
        HOOP_HALF_WIDTH,
        kit.detail.sides(STAVES),
        HOOP_SIDES,
      )
      // A hoop is a flat band: squash the ring's thickness to a few millimetres
      // across and keep its width up the barrel.
      .bent(|point| {
        let out = Vec3::new(point.x, 0.0, point.z);
        let reach = out.length();
        let flat = radius_at(share) + (reach - radius_at(share)) * HOOP_FLATNESS;

        out.unit_or(Vec3::X) * flat + Vec3::Y * point.y
      })
      .moved(Vec3::Y * (BARREL_HEIGHT * share));

      kit.solid(hoop, &iron(), Shading::Flat);
    }
  }

  if kit.shows(BUNG_RADIUS * 2.0) {
    let bung = lathe(
      &[
        (BUNG_RADIUS, 0.0),
        (BUNG_RADIUS * BUNG_TAPER, PROUD + STAVE),
      ],
      kit.detail.sides(BUNG_SIDES),
    )
    .placed(
      &crate::math::Frame::IDENTITY
        .turned_about(Vec3::X, FRAC_PI_2)
        .moved(Vec3::new(0.0, BARREL_HEIGHT / 2.0, BILGE - STAVE)),
    );

    kit.solid(bung, &dark_wood(), Shading::Soft);
  }
}

/// How thick a hoop is across, as a share of its width: a band a fifth as thick as it
/// is wide, which is a blacksmith's eighth-inch strap.
const HOOP_FLATNESS: f64 = 0.2;

/// How much narrower the bung is at its outer end than where it is driven in.
const BUNG_TAPER: f64 = 0.8;
