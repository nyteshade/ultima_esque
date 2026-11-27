//! A fountain: a round basin of coursed stone under a moulded coping, a pedestal and
//! a bowl, a jet, and streams falling from the bowl's lip.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::{torus, tube};

use crate::landmark::kit::{Coursing, Kit};
use crate::landmark::palette::{DAIS_STONE, PALE_STONE, STONE_MOTTLE, WATER};

/// Outside and inside radius of the basin's wall, in metres. Same values as in
/// `renderer/interiors/yard/fountain.js`: a town fountain's basin, 5.6 m across.
const BASIN: (f64, f64) = (2.8, 2.36);

/// Height of the basin's wall under its coping, in metres.
const WALL: f64 = 0.56;

/// The coping, turned on a lathe: (radius, height) in metres, a rounded nosing each
/// side of a flat top, 0.7 m up, to sit on and to rest a pail on.
const COPING: [(f64, f64); 9] = [
  (2.8, 0.56),
  (2.85, 0.6),
  (2.86, 0.65),
  (2.82, 0.7),
  (2.34, 0.7),
  (2.3, 0.65),
  (2.31, 0.6),
  (2.36, 0.56),
  (2.8, 0.56),
];

/// Height of the water in the basin, in metres. fountain.js has its top at 0.71, level
/// with the rim; a hand below the rim is where a fed basin stands.
const POOL_TOP: f64 = 0.58;

/// The pedestal and the bowl it carries, turned on a lathe: (radius, height), in
/// metres. A stepped foot, a moulded base, a baluster shaft of the 0.45 to 0.3 m of
/// fountain.js with an astragal, and a bowl 1.84 m across with a rolled lip.
const PEDESTAL: [(f64, f64); 24] = [
  (0.72, 0.0),
  (0.72, 0.72),
  (0.66, 0.76),
  (0.58, 0.78),
  (0.52, 0.86),
  (0.47, 0.9),
  (0.45, 0.96),
  (0.4, 1.2),
  (0.42, 1.38),
  (0.46, 1.42),
  (0.46, 1.47),
  (0.38, 1.52),
  (0.31, 1.8),
  (0.3, 2.02),
  (0.36, 2.1),
  (0.6, 2.24),
  (0.86, 2.36),
  (0.93, 2.41),
  (0.93, 2.45),
  (0.88, 2.47),
  (0.84, 2.45),
  (0.78, 2.4),
  (0.2, 2.3),
  (0.0, 2.3),
];

/// Radius and height of the water in the upper bowl, in metres.
const BOWL_POOL: (f64, f64) = (0.82, 2.42);

/// The jet: the height of its spout, how high the water rises above it, and its
/// radius at the spout, in metres.
const JET: (f64, f64, f64) = (2.6, 0.55, 0.03);

/// How many streams fall from the bowl. Same value as in fountain.js.
const STREAMS: usize = 6;

/// How far round the first stream is, in radians. Same value as in fountain.js.
const STREAM_TURN: f64 = 0.3;

/// Where a stream leaves the bowl and where it lands, as radii in metres. The second
/// is the same value as in fountain.js.
const STREAM_REACH: (f64, f64) = (0.93, 1.36);

/// Radius of a stream where it leaves the bowl and where it lands, in metres. Same
/// values as in fountain.js.
const STREAM_RADII: (f64, f64) = (0.035, 0.06);

/// How many pieces a stream's fall is drawn in up close.
const STREAM_PIECES: usize = 8;

/// How many sides the basin has up close.
const SIDES: usize = 48;

/// How many sides the basin and the bell that stands for all above it are given on
/// the horizon, before the level's own halvings: enough that the basin covers what a
/// round one does seen from above.
const HORIZON_SIDES: (usize, usize) = (64, 32);

/// Radius of that bell at the basin's rim and at the bowl's lip, in metres: what the
/// pedestal, the bowl and the six streams cover between them, seen from the side.
const BELL: (f64, f64) = (0.45, 0.8);

/// Colour of the streams. Same value as in fountain.js.
const SPRAY: [u8; 3] = [0xcf, 0xe6, 0xee];

/// Seed of the stones. Any fixed number serves.
const SEED: u32 = 6_101;

/// Builds the fountain.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(DAIS_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let fine = Paint::new(PALE_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let water = Paint::new(WATER, Surface::Water);
  let spray = Paint::new(SPRAY, Surface::Water);
  let rim = COPING[3].1;
  let middle = (BASIN.0 + BASIN.1) / 2.0;

  kit.collide(Collider::round(0.0, 0.0, BASIN.0, rim));

  if kit.is_horizon() {
    // The basin, and the pedestal, bowl and falling water together as one bell.
    kit.add(
      &kit.turned(&[(BASIN.0, 0.0), (BASIN.0, rim)], HORIZON_SIDES.0),
      &stone,
      Shading::Soft,
    );
    kit.add(
      &kit.turned(&[(BELL.0, rim), (BELL.1, 2.45)], HORIZON_SIDES.1),
      &spray,
      Shading::Soft,
    );

    return kit.finish();
  }

  kit.coursed(
    &Coursing {
      length: TAU * middle,
      base: 0.0,
      height: WALL,
      thickness: BASIN.0 - BASIN.1,
      course: 0.28,
      stone: 0.6,
      loops: true,
      segments: SIDES,
    },
    Coursing::round(middle),
    &stone,
    SEED,
  );
  kit.add(&kit.turned(&COPING, SIDES), &fine, Shading::Soft);
  kit.add(
    &kit.turned(&[(BASIN.1 + 0.02, 0.0), (BASIN.1 + 0.02, POOL_TOP)], SIDES),
    &water,
    Shading::Soft,
  );

  let outline: Vec<(f64, f64)> = PEDESTAL
    .iter()
    .enumerate()
    .filter(|(number, _)| kit.is_close() || number % 2 == 1)
    .map(|(_, &point)| point)
    .collect();

  kit.add(&kit.turned(&outline, SIDES * 2 / 3), &fine, Shading::Soft);
  kit.add(
    &kit.turned(
      &[
        (BOWL_POOL.0, BOWL_POOL.1 - 0.08),
        (BOWL_POOL.0, BOWL_POOL.1),
      ],
      SIDES / 2,
    ),
    &water,
    Shading::Soft,
  );

  // The jet: a spout in the bowl and a column of water that rises and falls back.
  let (spout, rise, radius) = JET;

  kit.add(
    &kit.turned(
      &[(0.09, 2.3), (0.05, 2.48), (0.07, 2.52), (0.035, spout)],
      12,
    ),
    &fine,
    Shading::Soft,
  );
  kit.add(
    &tube(
      &[
        (Vec3::Y * spout, radius),
        (Vec3::Y * (spout + rise * 0.7), radius * 1.3),
        (Vec3::Y * (spout + rise), radius * 2.4),
        (Vec3::Y * (spout + rise * 1.05), 0.0),
      ],
      kit.sides(8).max(5),
    ),
    &spray,
    Shading::Soft,
  );

  // The streams from the bowl's lip, each falling in an arc to the pool.
  let pieces = kit.bands(STREAM_PIECES).max(2);
  let lip = PEDESTAL[17].1;

  for stream in 0..STREAMS {
    let out = Vec3::X.turned_y(STREAM_TURN + TAU * real(stream) / real(STREAMS));
    let path: Vec<(Vec3, f64)> = (0..=pieces)
      .map(|piece| {
        let share = real(piece) / real(pieces);
        // Thrown out level and falling as the square of the time.
        let reach = STREAM_REACH.0 + (STREAM_REACH.1 - STREAM_REACH.0) * share;
        let height = lip - (lip - POOL_TOP) * share * share;

        (
          out * reach + Vec3::Y * height,
          STREAM_RADII.0 + (STREAM_RADII.1 - STREAM_RADII.0) * share,
        )
      })
      .collect();

    kit.add(&tube(&path, kit.sides(8).max(5)), &spray, Shading::Soft);

    if kit.is_near() {
      // The ring each stream raises where it lands.
      kit.add(
        &torus(0.16, 0.015, 12, 4).moved(out * STREAM_REACH.1 + Vec3::Y * POOL_TOP),
        &spray,
        Shading::Soft,
      );
    }
  }

  kit.finish()
}
