//! A high table: the lord's table on the dais, under a white cloth.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::{real, whole};

use super::super::across::Across;
use super::super::extent::Extent;
use super::super::form::draped;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, linen, pewter, wood};
use super::super::piece::Piece;
use super::super::piece_extent::TABLE_HEIGHT;
use super::super::wares::{JUG_HEIGHT, PLATE_RADIUS, jug, mug, plate};

/// Depth of the high table, in metres: 0.9. The household sat along one side only,
/// facing the hall, so the board is no deeper than a server can reach across.
const DEPTH: f64 = 0.9;

/// Thickness of the top, in metres: two-inch oak.
const TOP: f64 = 0.05;

/// Width of one plank of the top, in metres.
const PLANK: f64 = 0.3;

/// Radius of the turned legs at their thickest, in metres: four-inch stock.
const LEG: f64 = 0.055;

/// A leg's outline as the turner cuts it, each (share of its radius, share of its
/// height): a foot block, a ring, a bulbous vase, a ring and the block under the top.
const LEG_OUTLINE: [(f64, f64); 10] = [
  (0.9, 0.0),
  (0.9, 0.1),
  (0.6, 0.14),
  (0.8, 0.2),
  (1.0, 0.42),
  (0.55, 0.72),
  (0.8, 0.78),
  (0.6, 0.82),
  (0.9, 0.86),
  (0.9, 1.0),
];

/// Sides of a leg up close.
const LEG_SIDES: usize = 16;

/// The farthest apart two pairs of legs stand along the table, in metres.
const LEG_SPAN: f64 = 1.8;

/// How far in from the top's edge the legs stand, in metres.
const LEG_INSET: f64 = 0.12;

/// The rail under the top and the stretcher near the floor: each (height of its foot,
/// its own height), in metres; and their thickness.
const RAILS: ([(f64, f64); 2], f64) = ([(0.08, 0.06), (0.6, 0.1)], 0.035);

/// How far the cloth hangs down all round, in metres: to the diners' knees, as a
/// cloth laid square on a board three feet deep does.
const CLOTH_DROP: f64 = 0.45;

/// How far the cloth stands off the top and its edges, in metres: its own thickness.
const CLOTH_OFF: f64 = 0.004;

/// How deep the hanging cloth's folds are, in metres.
const CLOTH_FOLD: f64 = 0.018;

/// How long one fold of the hanging cloth is along its edge, in metres.
const FOLD_PITCH: f64 = 0.4;

/// How many squares a metre of cloth is cut into, up close.
const SQUARES_PER_METRE: f64 = 12.0;

/// The room a high table `width` metres long takes.
pub(in crate::furniture) fn high_table_extent(width: f64) -> Extent {
  Extent::floor(
    width + (CLOTH_OFF * 2.0 + CLOTH_FOLD + CORNER_FOLD) * 2.0,
    DEPTH + (CLOTH_OFF * 2.0 + CLOTH_FOLD + CORNER_FOLD) * 2.0,
    TABLE_HEIGHT + CLOTH_OFF * 2.0 + JUG_HEIGHT,
  )
}

/// A high table `width` metres long, its diners along its north side: a thick plank
/// top on pairs of turned legs tied by rails, under a linen cloth that hangs in folds
/// nearly to the floor on the side the hall sees.
pub(in crate::furniture) fn high_table(kit: &mut Kit, piece: &Piece, width: f64) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &linen());

    return;
  }

  let under = TABLE_HEIGHT - TOP;
  let (leg_x, leg_z) = (width / 2.0 - LEG_INSET, DEPTH / 2.0 - LEG_INSET);
  let pairs = whole(leg_x * 2.0 / LEG_SPAN) + 2;

  kit.planks(
    &wood(),
    [width, TOP, DEPTH],
    Vec3::Y * under,
    Across::Z,
    PLANK,
  );

  for pair in 0..pairs {
    let x = leg_x * (real(pair) / real(pairs - 1) * 2.0 - 1.0);

    for side in [-1.0, 1.0] {
      kit.spindle(
        &dark_wood(),
        &LEG_OUTLINE,
        (LEG, under),
        LEG_SIDES,
        Vec3::new(x, 0.0, side * leg_z),
      );
    }

    for (foot, height) in RAILS.0 {
      kit.worn(
        &dark_wood(),
        [RAILS.1, height, leg_z * 2.0],
        Vec3::new(x, foot, 0.0),
      );
    }
  }

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [leg_x * 2.0, RAILS.0[1].1, RAILS.1],
      Vec3::new(0.0, RAILS.0[1].0, side * leg_z),
    );
  }

  cloth(kit, width);
}

/// The cloth: one sheet over the top and one down each side, each hanging in folds.
fn cloth(kit: &mut Kit, width: f64) {
  let top = TABLE_HEIGHT + CLOTH_OFF;
  let (half_width, half_depth) = (width / 2.0 + CLOTH_OFF, DEPTH / 2.0 + CLOTH_OFF);
  let detail = kit.detail;
  let squares = |span: f64| detail.bands(crate::number::nearest(span * SQUARES_PER_METRE).max(1));
  let white = linen();

  kit.sheet(
    draped(1, 1, |u, v| {
      Vec3::new(
        (u * 2.0 - 1.0) * half_width,
        top,
        (v * 2.0 - 1.0) * half_depth,
      )
    }),
    &white,
    Shading::Flat,
  );

  // Each hanging side, going round the table: from one corner of the top to the next.
  let corners = [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];

  for side in 0..corners.len() {
    let (from, to) = (corners[side], corners[(side + 1) % corners.len()]);
    let (from, to) = (
      Vec3::new(from.0 * half_width, top, from.1 * half_depth),
      Vec3::new(to.0 * half_width, top, to.1 * half_depth),
    );
    let along = (to - from).length();
    let heading = (to - from).unit_or(Vec3::X);
    // Outward from the table: to the right of the way round it.
    let outward = heading.cross(Vec3::Y) * -1.0;
    let folds = (along / FOLD_PITCH).round().max(1.0);
    // Where the cloth is at a share along this side and down it. At a corner the
    // spare cloth of two sides hangs out in one deep fold along the diagonal, which
    // both sides share, so the cloth is whole round the corner.
    let hung = |u: f64, v: f64| {
      let fold = (u * folds * TAU).sin().abs() * CLOTH_FOLD * v;
      let near = |share: f64| (-(share * along) / CORNER_REACH).exp() * CORNER_FOLD * v;
      let flare = (outward - heading) * near(u) + (outward + heading) * near(1.0 - u);

      from.lerp(to, u) - Vec3::Y * (CLOTH_DROP * v) + outward * fold + flare
    };

    kit.sheet(
      draped(squares(along), squares(CLOTH_DROP), hung),
      &white,
      Shading::Soft,
    );

    if kit.shows(HEM) {
      // The hem: the cloth doubled along its foot, a shade darker for its thickness.
      let from_hem = 1.0 - HEM / CLOTH_DROP;

      kit.sheet(
        draped(squares(along), 1, |u, v| {
          hung(u, from_hem + (1.0 - from_hem) * v) + outward * CLOTH_OFF
        }),
        &white.toned(HEM_TONE),
        Shading::Soft,
      );
    }
  }

  // The jugs stand a third as high again as the board: they are kept as far off as
  // the table's own outline is.
  if !kit.shows(JUG_HEIGHT / 2.0) {
    return;
  }

  // The board is laid: a trencher and a cup at each place along the diners' side, a
  // jug of wine between each two.
  let places = crate::number::whole(width / PLACE).max(1);

  for place in 0..places {
    let x = PLACE * (real(place) - real(places - 1) / 2.0);
    let setting = Vec3::new(x, top + CLOTH_OFF, -DEPTH / 2.0 + PLATE_RADIUS * PLACE_IN);

    plate(kit, &pewter(), setting);
    mug(
      kit,
      setting + Vec3::new(PLATE_RADIUS * CUP_OUT, 0.0, PLATE_RADIUS),
    );

    if place + 1 < places {
      jug(
        kit,
        &pewter(),
        setting + Vec3::new(PLACE / 2.0, 0.0, DEPTH / 2.0),
      );
    }
  }
}

/// How far the deep fold at each corner of the cloth stands out along the diagonal at
/// its foot, in metres.
const CORNER_FOLD: f64 = 0.05;

/// How far along a side from its corner the corner's fold dies away, in metres.
const CORNER_REACH: f64 = 0.12;

/// Height of the cloth's hem, in metres: an inch and a half, turned twice.
const HEM: f64 = 0.04;

/// How much darker the doubled hem is than the single cloth.
const HEM_TONE: f64 = 0.88;

/// How far apart the diners' places are along the board, in metres: two feet and a
/// quarter, an elbow's room.
const PLACE: f64 = 0.7;

/// How far in from the diners' edge the middle of a trencher lies, in plate radii.
const PLACE_IN: f64 = 1.8;

/// How far to the right of a trencher its cup stands, in plate radii.
const CUP_OUT: f64 = 1.5;
