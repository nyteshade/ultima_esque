//! A full sack of grain or meal, tied at the neck.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::number::real;

use super::kit::{Kit, Section, loft};
use super::palette::{ROPE, SACKING};

/// Height of a full sack stood on end, in metres. A four-bushel corn sack is about
/// 0.55 m across laid flat and 1 m long; filled and tied it stands about 0.85 m.
pub(crate) const SACK_HEIGHT: f64 = 0.85;

/// Half the width of a full sack at its belly, in metres.
pub(crate) const SACK_HALF_WIDTH: f64 = 0.24;

/// How deep a full sack is from front to back, as a share of its width: the cloth is
/// two flat sides sewn together, so it fills to an oval, not a circle.
const SACK_DEPTH: f64 = 0.72;

/// The sack's outline from its foot to the tie: (share of its height, share of its
/// belly's width). It bulges low, where the grain settles, and narrows to the tie.
const OUTLINE: [(f64, f64); 9] = [
  (0.0, 0.72),
  (0.06, 0.93),
  (0.2, 1.0),
  (0.45, 0.97),
  (0.65, 0.85),
  (0.8, 0.62),
  (0.88, 0.3),
  (0.9, 0.16),
  (1.0, 0.34),
];

/// From which point of [`OUTLINE`] the cloth is gathered into pleats toward the tie.
const GATHERED_FROM: usize = 5;

/// How many pleats the gathered neck has.
const PLEATS: f64 = 7.0;

/// How deep the pleats are, as a share of the neck's radius.
const PLEAT_DEPTH: f64 = 0.18;

/// How many sides a sack has up close.
const SIDES: usize = 20;

/// Which point of [`OUTLINE`] the cord is tied at.
const TIE: usize = 7;

/// Thickness of the cord, as a radius in metres.
const CORD: f64 = 0.012;

/// Adds a full sack, `scale` times the usual size, standing on its foot at the
/// placement's origin (lay it down by tipping the placement).
pub(crate) fn sack(kit: &mut Kit, frame: &Frame, scale: f64, tone: f64) {
  let cloth = Paint::new(SACKING, Surface::Cloth)
    .toned(tone)
    .mottled(SACK_MOTTLE);
  let (height, half) = (SACK_HEIGHT * scale, SACK_HALF_WIDTH * scale);

  if !kit.is_close() {
    kit.place(
      crate::shape::frustum(half, half * 0.8, height * 0.9, kit.sides(SIDES))
        .bent(|point| Vec3::new(point.x, point.y, point.z * SACK_DEPTH)),
      frame,
      &cloth,
      Shading::Soft,
    );

    return;
  }

  let sections: Vec<Section> = OUTLINE
    .iter()
    .map(|&(up, wide)| {
      Section::level(
        Vec3::Y * (height * up),
        half * wide,
        half * wide * SACK_DEPTH.max(wide.min(1.0) * 0.0 + SACK_DEPTH),
        0.0,
      )
    })
    .collect();
  let skin = loft(&sections, kit.sides(SIDES), |section, angle| {
    if section < GATHERED_FROM {
      1.0
    } else {
      let gathered = real(section - GATHERED_FROM + 1) / real(OUTLINE.len() - GATHERED_FROM);

      1.0 + PLEAT_DEPTH * gathered * (PLEATS * angle).cos()
    }
  });

  kit.place(skin, frame, &cloth, Shading::Round);

  if let (true, Some(&(up, wide))) = (kit.shows(CORD * scale * 4.0), OUTLINE.get(TIE)) {
    let cord = crate::shape::torus(half * wide * 1.15, CORD * scale, kit.sides(SIDES), 4)
      .moved(Vec3::Y * (height * up));

    kit.place(
      cord,
      frame,
      &Paint::new(ROPE, Surface::Cloth),
      Shading::Soft,
    );
  }
}

/// How far a sack's colour wanders over its cloth, as a share: stains and wear.
const SACK_MOTTLE: f64 = 0.06;

/// The placement of a sack lying on its side on a floor at `at` (the point under its
/// middle), its neck pointing along the bearing `turn` (0 is south, growing eastward).
pub(crate) fn lying(at: Vec3, turn: f64, scale: f64) -> Frame {
  Frame::IDENTITY
    .moved(Vec3::Y * (-SACK_HEIGHT * scale / 2.0))
    .turned_about(Vec3::X, FRAC_PI_2)
    .moved(Vec3::Y * (SACK_HALF_WIDTH * scale * SACK_DEPTH))
    .turned_y(turn)
    .moved(at)
}
