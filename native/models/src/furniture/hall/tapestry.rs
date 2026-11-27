//! A woven hanging on a wall.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Wind};

use super::super::extent::{Extent, Standing};
use super::super::form::{draped, woven};
use super::super::kit::Kit;
use super::super::palette::{cloth, dark_wood, iron, mixed};
use super::super::piece::Piece;

/// Radius of the rod the hanging is laced to, in metres: an inch-and-a-half pole.
const ROD: f64 = 0.02;

/// Sides of the rod up close.
const ROD_SIDES: usize = 8;

/// How far the rod stands out beyond the cloth at each end, in metres.
const ROD_OVER: f64 = 0.06;

/// How far out from the wall the rod hangs on its hooks, in metres.
const REACH: f64 = 0.05;

/// How far the cloth's folds stand in and out, in metres: a heavy weave hangs nearly
/// flat, rippling by an inch.
const FOLD: f64 = 0.022;

/// How long one ripple of the cloth is across it, in metres.
const RIPPLE: f64 = 0.55;

/// Width of the border round the field, in metres: a hand's breadth.
const BORDER: f64 = 0.1;

/// How many squares a metre of cloth is cut into, up close.
const SQUARES_PER_METRE: f64 = 10.0;

/// How much of the wind the cloth feels: indoors there are only draughts.
const DRAUGHT: f64 = 0.15;

/// The room a hanging `width` metres wide takes, hung with its rod `top` metres above
/// the floor.
pub(in crate::furniture) fn tapestry_extent(width: f64, top: f64) -> Extent {
  Extent::floor(width + ROD_OVER * 2.0, (REACH + FOLD) * 2.0, top + ROD).standing(Standing::Wall)
}

/// A hanging on the wall to the north: `size` is the cloth's width and its drop in
/// metres, `top` the height of its rod above the floor. A field of `color` with two
/// woven bands, inside a border of `border`, hung in shallow folds from a rod on two
/// iron hooks.
pub(in crate::furniture) fn tapestry(
  kit: &mut Kit,
  piece: &Piece,
  size: (f64, f64),
  top: f64,
  colors: ([u8; 3], [u8; 3]),
) {
  let (width, drop) = size;
  let wall = -piece.extent().half_depth;
  let hang_z = wall + REACH + FOLD;
  let half_rod = width / 2.0 + ROD_OVER;

  if !kit.is_stand_in() {
    kit.bar(
      &dark_wood(),
      Vec3::new(-half_rod, top, hang_z),
      Vec3::new(half_rod, top, hang_z),
      ROD,
      ROD_SIDES,
    );

    if kit.shows(ROD) {
      for side in [-1.0, 1.0] {
        let x = side * (width / 2.0 + ROD_OVER / 2.0);

        kit.block(
          &iron(),
          [ROD, ROD, hang_z - wall],
          Vec3::new(x, top - ROD * 2.0, (wall + hang_z) / 2.0),
        );
      }
    }
  }

  let hung = |paint: Paint| paint.blown(Wind::Even(DRAUGHT));
  // Where the cloth is at a share across it (0 at the west edge) and down it.
  let point = |u: f64, v: f64| {
    let fold = (u * width / RIPPLE * TAU).sin() * FOLD * (HELD + (1.0 - HELD) * v);

    Vec3::new((u - 0.5) * width, top - ROD - drop * v, hang_z + fold)
  };
  let (detail, kit_is_stand_in) = (kit.detail, kit.is_stand_in());
  let squares = |span: f64| detail.bands(crate::number::nearest(span * SQUARES_PER_METRE).max(1));
  let mut patch = |from: (f64, f64), to: (f64, f64), paint: &Paint| {
    let shape = draped(
      squares((to.0 - from.0) * width),
      squares((to.1 - from.1) * drop),
      |u, v| point(from.0 + (to.0 - from.0) * u, from.1 + (to.1 - from.1) * v),
    );

    kit.sheet(shape, paint, Shading::Soft);
  };
  let (edge_u, edge_v) = ((BORDER / width).min(0.25), (BORDER / drop).min(0.25));
  let (field, edging) = (hung(cloth(colors.0)), hung(cloth(colors.1)));

  if kit_is_stand_in {
    // From the horizon the border cannot be told from the field: the whole hanging
    // takes the colour the field, its device and the border mix to, each by its share.
    let (inner_u, inner_v) = (1.0 - edge_u * 2.0, 1.0 - edge_v * 2.0);
    let woven = mixed(
      &field,
      &edging,
      device_share((width * inner_u, drop * inner_v)),
    );

    patch(
      (0.0, 0.0),
      (1.0, 1.0),
      &mixed(&woven, &edging, 1.0 - inner_u * inner_v),
    );

    return;
  }

  patch((0.0, 0.0), (1.0, edge_v), &edging);
  patch((0.0, 1.0 - edge_v), (1.0, 1.0), &edging);
  patch((0.0, edge_v), (edge_u, 1.0 - edge_v), &edging);
  patch((1.0 - edge_u, edge_v), (1.0, 1.0 - edge_v), &edging);

  if detail.is_near() {
    // Up close the field is woven: a diaper of small lozenges, and in its middle a
    // shield charged with a chevron.
    let (inner_u, inner_v) = (1.0 - edge_u * 2.0, 1.0 - edge_v * 2.0);
    let (field_width, field_drop) = (width * inner_u, drop * inner_v);
    let pick = |u: f64, v: f64| {
      device(
        (field_width, field_drop),
        (u - 0.5) * field_width,
        (v - 0.5) * field_drop,
      )
    };
    let knots = crate::number::real(detail.count(KNOTS).max(1));
    let columns = crate::number::nearest((knots * field_width / field_drop).sqrt()).max(1);
    let rows = crate::number::nearest((knots * field_drop / field_width).sqrt()).max(1);
    let sheets = woven(
      columns,
      rows,
      2,
      |u, v| point(edge_u + inner_u * u, edge_v + inner_v * v),
      pick,
    );

    for (sheet, paint) in sheets.into_iter().zip([&field, &edging]) {
      kit.sheet(sheet, paint, Shading::Soft);
    }

    return;
  }

  // Farther off the lozenges are lost in the field, which takes the colour the two mix
  // to; the shield is still drawn, in the same loose squares, while it can be told
  // from the field, and after that is mixed in too.
  let (inner_u, inner_v) = (1.0 - edge_u * 2.0, 1.0 - edge_v * 2.0);
  let (field_width, field_drop) = (width * inner_u, drop * inner_v);
  let knots = crate::number::real(detail.count(KNOTS).max(1));
  let aspect = field_width / field_drop;
  // The shield is drawn while the squares are fine enough to draw it: so many across
  // its width. On fewer, which squares take its colour is a matter of where their
  // middles fall, and the hanging's colour wanders from one level to the next.
  let squares_across_shield =
    (knots * aspect).sqrt() * field_width.min(field_drop) * SHIELD * 2.0 / field_width;
  let charged = squares_across_shield >= SHIELD_SQUARES;
  let ground = if charged {
    mixed(&field, &edging, LOZENGES)
  } else {
    mixed(&field, &edging, device_share((field_width, field_drop)))
  };
  let sheets = woven(
    crate::number::nearest((knots * aspect).sqrt()).max(1),
    crate::number::nearest((knots / aspect).sqrt()).max(1),
    2,
    |u, v| point(edge_u + inner_u * u, edge_v + inner_v * v),
    |u, v| {
      if charged {
        shield(
          (field_width, field_drop),
          (u - 0.5) * field_width,
          (v - 0.5) * field_drop,
        )
        .unwrap_or(0)
      } else {
        0
      }
    },
  );

  for (sheet, paint) in sheets.into_iter().zip([&ground, &edging]) {
    kit.sheet(sheet, paint, Shading::Soft);
  }
}

/// The share of the field its diaper of lozenges covers: each is a diamond reaching
/// [`DIAPER_SHARE`] of the spacing from its middle, so twice that share squared.
const LOZENGES: f64 = 2.0 * DIAPER_SHARE * DIAPER_SHARE;

/// How much of their depth the folds have at the rod, where the lacing holds the cloth
/// nearly flat; they reach their whole depth at the hem.
const HELD: f64 = 0.25;

/// How many squares the woven field is drawn in, up close at the stock quality.
const KNOTS: usize = 3000;

/// Half the width of the shield in the middle of the field, as a share of the field's
/// lesser side.
const SHIELD: f64 = 0.3;

/// The fewest squares across the shield's width for it to be drawn in them: six, so
/// its point and its chevron each take whole squares.
const SHIELD_SQUARES: f64 = 6.0;

/// How far the shield's flat top stands above its middle, and how far its point hangs
/// below, in its own half-widths: a heater shield, a little longer than it is wide.
const SHIELD_TOP: f64 = 1.0;

/// See [`SHIELD_TOP`].
const SHIELD_POINT: f64 = 1.3;

/// The chevron on the shield: how far above the shield's middle its point lies, how
/// steeply its arms fall, and half its thickness, in the shield's half-widths.
const CHEVRON: (f64, f64, f64) = (0.25, 0.8, 0.16);

/// How far apart the lozenges of the field's diaper are, in metres.
const DIAPER: f64 = 0.28;

/// How large each lozenge is, as a share of that spacing from its middle to its points.
const DIAPER_SHARE: f64 = 0.16;

/// Which of the two colours (0 the field's, 1 the border's) the woven field of a
/// hanging has at a place `x` east and `y` below its middle, in metres, the field being
/// `size` (width, drop): a diaper of small lozenges, and in the middle a shield
/// charged with a chevron.
fn device(size: (f64, f64), x: f64, y: f64) -> usize {
  if let Some(charge) = shield(size, x, y) {
    return charge;
  }

  let lozenge =
    ((x / DIAPER).rem_euclid(1.0) - 0.5).abs() + ((y / DIAPER).rem_euclid(1.0) - 0.5).abs();

  usize::from(lozenge < DIAPER_SHARE)
}

/// Which of the two colours the shield in the middle of a woven field `size` has at a
/// place `x` east and `y` below the field's middle (1 the shield's own, 0 the chevron
/// across it), or `None` outside the shield.
fn shield(size: (f64, f64), x: f64, y: f64) -> Option<usize> {
  let shield = size.0.min(size.1) * SHIELD;
  let within = if y < 0.0 {
    y > -shield * SHIELD_TOP && x.abs() < shield
  } else {
    y < shield * SHIELD_POINT && x.abs() < shield * (1.0 - (y / (shield * SHIELD_POINT)).powi(2))
  };
  let chevron = (y + shield * CHEVRON.0 + (shield - x.abs()) * CHEVRON.1 - shield).abs();

  within.then(|| usize::from(chevron >= shield * CHEVRON.2))
}

/// How many places across and down the field its device is read at to find how much
/// of it is the border's colour, for the one paint it shows as from far off.
const READINGS: usize = 48;

/// The share of a woven field `size` (width, drop) that is the border's colour.
fn device_share(size: (f64, f64)) -> f64 {
  let mut charged = 0;

  for row in 0..READINGS {
    for column in 0..READINGS {
      let place = |at: usize, span: f64| {
        span * ((crate::number::real(at) + 0.5) / crate::number::real(READINGS) - 0.5)
      };

      charged += device(size, place(column, size.0), place(row, size.1));
    }
  }

  crate::number::real(charged) / crate::number::real(READINGS * READINGS)
}
