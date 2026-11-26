//! A fountain in a round basin.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::{cylinder, lathe, tube};

use crate::landmark::kit::{Kit, THIN_SIDES};
use crate::landmark::palette::{DAIS_STONE, STONE_MOTTLE, WATER};

/// The basin's wall turned on a lathe: (radius, height), in metres, a closed ring. The
/// 2.8 m foot, 2.6 m rim and 0.7 m height are from
/// `renderer/interiors/yard/fountain.js`: a market-square basin 5.5 m across, of a size
/// with those in many old towns. The wall is a foot thick with a rounded coping.
const BASIN: [(f64, f64); 8] = [
  (2.8, 0.0),
  (2.68, 0.58),
  (2.74, 0.62),
  (2.7, 0.7),
  (2.36, 0.7),
  (2.32, 0.62),
  (2.36, 0.0),
  (2.8, 0.0),
];

/// Radius of the water in the basin, in metres: to the inside of the wall.
const POOL: f64 = 2.36;

/// Height of the water in the basin, in metres. fountain.js has its top at 0.71, level
/// with the rim; a hand below the rim is where a fed basin stands.
const POOL_TOP: f64 = 0.58;

/// The pedestal and the bowl it carries, turned on a lathe: (radius, height), in
/// metres. A stepped foot, a shaft of the 0.45 to 0.3 m of fountain.js, and a bowl 0.9 m
/// in radius at 2.45 m, dished to hold water.
const PEDESTAL: [(f64, f64); 13] = [
  (0.7, 0.0),
  (0.7, 0.75),
  (0.5, 0.85),
  (0.45, 0.95),
  (0.36, 1.5),
  (0.3, 2.05),
  (0.36, 2.15),
  (0.9, 2.38),
  (0.92, 2.45),
  (0.84, 2.45),
  (0.8, 2.4),
  (0.2, 2.3),
  (0.0, 2.3),
];

/// Which point of [`PEDESTAL`] is the lip the water falls from.
const BOWL_LIP: usize = 8;

/// Radius and height of the water in the upper bowl, in metres.
const BOWL_POOL: (f64, f64) = (0.82, 2.42);

/// Depth of the water drawn in the upper bowl, in metres.
const BOWL_DEPTH: f64 = 0.08;

/// How many streams fall from the bowl. Same value as in fountain.js.
const STREAMS: usize = 6;

/// How far round the first stream is, in radians. Same value as in fountain.js.
const STREAM_TURN: f64 = 0.3;

/// Where a stream lands, as a radius in metres. Same value as in fountain.js.
const STREAM_REACH: f64 = 1.36;

/// Radius of a stream where it leaves the bowl and where it lands, in metres. Same
/// values as in fountain.js.
const STREAM_RADII: (f64, f64) = (0.035, 0.06);

/// How many pieces a stream's fall is drawn in up close.
const STREAM_PIECES: usize = 6;

/// How many sides the basin has up close.
const SIDES: usize = 40;

/// Colour of the streams. Same value as in fountain.js.
const SPRAY: [u8; 3] = [0xcf, 0xe6, 0xee];

/// Builds the fountain.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(DAIS_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let water = Paint::new(WATER, Surface::Water);
  let sides = kit.sides(SIDES);
  let rim = BASIN[3].1;

  kit.collide(Collider::round(0.0, 0.0, BASIN[0].0, rim));

  if kit.is_horizon() {
    kit.add(&cylinder(BASIN[0].0, rim, sides), &stone, Shading::Soft);
    kit.add(
      &cylinder(PEDESTAL[3].0, BOWL_POOL.1, sides),
      &stone,
      Shading::Soft,
    );

    return kit.finish();
  }

  kit.add(&lathe(&BASIN, sides), &stone, Shading::Soft);
  kit.add(&cylinder(POOL, POOL_TOP, sides), &water, Shading::Soft);
  kit.add(
    &lathe(&PEDESTAL, kit.sides(SIDES / 2)),
    &stone,
    Shading::Soft,
  );
  kit.add(
    &cylinder(BOWL_POOL.0, BOWL_DEPTH, kit.sides(SIDES / 2))
      .moved(Vec3::Y * (BOWL_POOL.1 - BOWL_DEPTH)),
    &water,
    Shading::Soft,
  );

  if kit.shows(STREAM_RADII.1 * 2.0) {
    let pieces = detail.bands(STREAM_PIECES);
    let (lip, top) = PEDESTAL[BOWL_LIP];

    for stream in 0..STREAMS {
      let out = Vec3::Z.turned_y(TAU * real(stream) / real(STREAMS) + STREAM_TURN);
      // Water thrown level off the lip falls in a parabola.
      let path: Vec<(Vec3, f64)> = (0..=pieces)
        .map(|piece| {
          let share = real(piece) / real(pieces);
          let reach = lip + (STREAM_REACH - lip) * share;
          let height = top - (top - POOL_TOP) * share * share;

          (
            out * reach + Vec3::Y * height,
            STREAM_RADII.0 + (STREAM_RADII.1 - STREAM_RADII.0) * share,
          )
        })
        .collect();

      kit.add(
        &tube(&path, kit.sides(THIN_SIDES)),
        &Paint::new(SPRAY, Surface::Water),
        Shading::Soft,
      );
    }
  }

  kit.finish()
}
