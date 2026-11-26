//! A rug.

use crate::math::Vec3;

use super::super::kit::Kit;
use super::super::palette::cloth;
use super::super::piece::Piece;
use super::super::piece_extent::RUG_THICKNESS;

/// Colour of a rug's border. Same value as the border in
/// `renderer/interiors/furniture/rug.js`.
const BORDER: [u8; 3] = [0xc9, 0xa2, 0x4a];

/// The border's outer edge, as a share of the rug's width and of its depth. Same values
/// as in rug.js.
const BORDER_SHARE: (f64, f64) = (0.86, 0.92);

/// The inner field, as a share of the rug's width and of its depth. Same values as in
/// rug.js.
const FIELD_SHARE: (f64, f64) = (0.78, 0.88);

/// How far the fringe hangs out at each end, in metres.
const FRINGE: f64 = 0.05;

/// Width of one tassel of the fringe, in metres.
const TASSEL: f64 = 0.03;

/// Width of the diamond in the middle of the field, as a share of the rug's width.
const MEDALLION_SHARE: f64 = 0.3;

/// A rug `width` by `depth` metres in `color`: a ground, a gold border and an inner
/// field, each a pile's height above the last, a medallion, and a fringe at each end.
pub(in crate::furniture) fn rug(
  kit: &mut Kit,
  piece: &Piece,
  width: f64,
  depth: f64,
  color: [u8; 3],
) {
  let wool = cloth(color);

  if kit.is_stand_in() || !kit.shows(FRINGE) {
    kit.stand_in(piece, &wool);

    return;
  }

  let woven = depth - FRINGE * 2.0;
  let layer = RUG_THICKNESS / LAYERS;

  kit.block(&wool, [width, layer, woven], Vec3::ZERO);
  kit.block(
    &cloth(BORDER),
    [width * BORDER_SHARE.0, layer * 2.0, woven * BORDER_SHARE.1],
    Vec3::ZERO,
  );
  kit.block(
    &wool,
    [
      width * FIELD_SHARE.0,
      layer * FIELD_LAYERS,
      woven * FIELD_SHARE.1,
    ],
    Vec3::ZERO,
  );

  // A diamond in the middle of the field, in the border's colour.
  let medallion = crate::shape::block(
    width * MEDALLION_SHARE,
    RUG_THICKNESS,
    width * MEDALLION_SHARE,
  )
  .placed(&crate::math::Frame::IDENTITY.turned_y(std::f64::consts::FRAC_PI_4));

  if width * MEDALLION_SHARE * std::f64::consts::SQRT_2 < woven * FIELD_SHARE.1 {
    kit.solid(medallion, &cloth(BORDER), crate::mesh::Shading::Flat);
  }

  if kit.shows(TASSEL) {
    let tassels = crate::number::whole(width / (TASSEL * 2.0)).max(1);
    let pitch = width / crate::number::real(tassels);

    for end in [-1.0, 1.0] {
      for at in 0..tassels {
        let x = -width / 2.0 + pitch * (crate::number::real(at) + 0.5);

        kit.block(
          &cloth(BORDER),
          [TASSEL, layer, FRINGE],
          Vec3::new(x, 0.0, end * (woven / 2.0 + FRINGE / 2.0)),
        );
      }
    }
  }
}

/// How many layers of pile the rug is built in: ground, border, field and medallion.
const LAYERS: f64 = 4.0;

/// How many layers of pile high the inner field stands.
const FIELD_LAYERS: f64 = 3.0;
