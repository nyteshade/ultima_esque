//! A cloth banner hung from a pole on a wall.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Wind};
use crate::number::{real, whole};
use crate::shape::Shape;

use super::super::kit::Kit;
use super::super::palette::{cloth, dark_wood, gold};
use super::super::piece::Piece;
use super::super::piece_extent::{BANNER_HEIGHT, BANNER_WIDTH, SCONCE_REACH};

/// Radius of the pole, in metres. Same thickness as the 0.08 m pole in
/// `renderer/interiors/furniture/banner.js`.
const POLE_RADIUS: f64 = 0.04;

/// Sides of the pole up close.
const POLE_SIDES: usize = 8;

/// Width of the cloth, in metres. Same value as in banner.js.
const CLOTH_WIDTH: f64 = 1.1;

/// Length of the cloth at its two tails, in metres. Same value as in banner.js.
const CLOTH_LENGTH: f64 = 2.2;

/// How far up the cloth the notch between its two tails is cut, in metres.
const SWALLOW_TAIL: f64 = 0.45;

/// How far the cloth's folds stand out, in metres.
const FOLD_DEPTH: f64 = 0.03;

/// How many folds the cloth hangs in across its width.
const FOLDS: f64 = 3.0;

/// Width of the gold border down each edge, as a share of the cloth's width.
const BORDER_SHARE: f64 = 0.12;

/// How many strips the cloth is cut into across, up close.
const ACROSS: usize = 12;

/// How many strips the cloth is cut into down its length, up close.
const DOWN: usize = 10;

/// How near two cuts across the cloth may lie, as a share of its width, before they are
/// one: a millimetre.
const SAME_CUT: f64 = 1e-3;

/// How much of the wind the cloth feels: indoors there are only draughts.
const DRAUGHT: f64 = 0.25;

/// How far out from the wall the pole hangs, in metres.
const POLE_REACH: f64 = SCONCE_REACH / 2.0;

/// A banner of `color` cloth with gold borders, swallow-tailed, hanging in folds from a
/// pole held out from the wall to the north by two brackets.
pub(in crate::furniture) fn banner(kit: &mut Kit, piece: &Piece, color: [u8; 3]) {
  let wall = -piece.extent().half_depth;
  let pole_y = BANNER_HEIGHT - POLE_RADIUS;
  let pole_z = wall + POLE_REACH;
  let half_pole = BANNER_WIDTH / 2.0;

  if !kit.is_stand_in() {
    kit.rod(
      &dark_wood(),
      Vec3::new(-half_pole, pole_y, pole_z),
      Vec3::new(half_pole, pole_y, pole_z),
      (POLE_RADIUS, POLE_RADIUS),
      POLE_SIDES,
    );

    for side in [-1.0, 1.0] {
      let x = side * (half_pole - POLE_RADIUS * 2.0);

      // A plate on the wall, and an arm from it out to the pole. The arm starts its own
      // thickness out from the wall, so its slanted end does not go through it.
      kit.block(
        &dark_wood(),
        [PLATE, PLATE, POLE_RADIUS * BRACKET * 2.0],
        Vec3::new(
          x,
          pole_y - POLE_RADIUS - PLATE / 2.0,
          wall + POLE_RADIUS * BRACKET,
        ),
      );
      kit.rod(
        &dark_wood(),
        Vec3::new(x, pole_y - POLE_RADIUS, wall + POLE_RADIUS * BRACKET),
        Vec3::new(x, pole_y, pole_z),
        (POLE_RADIUS * BRACKET, POLE_RADIUS * BRACKET),
        POLE_SIDES,
      );
    }
  }

  let (across, down) = (kit.detail.bands(ACROSS).max(2), kit.detail.bands(DOWN));
  let half = CLOTH_WIDTH / 2.0;
  let top = pole_y - POLE_RADIUS;
  // Where the cloth is at a share across (0 at the west edge) and down (0 at the pole).
  let point = |u: f64, v: f64| {
    let x = -half + CLOTH_WIDTH * u;
    let notch = SWALLOW_TAIL * (1.0 - (x / half).abs());
    let length = CLOTH_LENGTH - notch;
    let fold = (u * FOLDS * std::f64::consts::TAU).sin() * FOLD_DEPTH * v;

    Vec3::new(x, top - length * v, pole_z + fold)
  };
  // The shares across the cloth a strip between two of them is cut at: evenly, `columns`
  // times, and also at the crest and trough of every fold within it, so that the folds
  // stand out as far at every level, seen edge on, however few the columns.
  let cuts = |from: f64, to: f64, columns: usize| {
    let mut cuts: Vec<f64> = (0..=columns)
      .map(|column| from + (to - from) * real(column) / real(columns))
      .collect();
    let extremes = whole(FOLDS * 2.0);

    for extreme in 0..extremes {
      let u = (real(extreme) + 0.5) / (FOLDS * 2.0);

      if u > from && u < to {
        cuts.push(u);
      }
    }

    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < SAME_CUT);
    cuts
  };
  // One strip of the cloth, cut across at the shares `cuts`.
  let strip = |cuts: &[f64]| {
    let mut shape = Shape::new();

    for row in 0..=down {
      for &u in cuts {
        shape.point(point(u, real(row) / real(down)));
      }
    }

    let width = crate::number::index(cuts.len());

    for row in 0..crate::number::index(down) {
      for column in 0..width.saturating_sub(1) {
        let near = row * width + column;

        shape.quad(near, near + width, near + width + 1, near + 1);
      }
    }

    shape
  };
  let hung = |paint: Paint| paint.blown(Wind::Even(DRAUGHT));

  kit.sheet(
    strip(&cuts(0.0, BORDER_SHARE, 1)),
    &hung(gold().on(crate::mesh::Surface::Cloth)),
    Shading::Soft,
  );
  kit.sheet(
    strip(&cuts(BORDER_SHARE, 1.0 - BORDER_SHARE, across)),
    &hung(cloth(color)),
    Shading::Soft,
  );
  kit.sheet(
    strip(&cuts(1.0 - BORDER_SHARE, 1.0, 1)),
    &hung(gold().on(crate::mesh::Surface::Cloth)),
    Shading::Soft,
  );
}

/// How thick the brackets that hold the pole are beside the pole.
const BRACKET: f64 = 0.6;

/// Side of the plate that fixes each bracket to the wall, in metres.
const PLATE: f64 = 0.08;
