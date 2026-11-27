//! A stone well under a small shingled roof, with a windlass, a rope and a bucket.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::{cylinder, lathe, torus};

use crate::landmark::kit::{Coursing, Kit, Pitch, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{
  DARK_TIMBER, GREY_STONE, IRON, ROPE, SHINGLE, STONE_MOTTLE, TIMBER,
};

/// Outside radius of the well's wall, in metres. A dug village well's shaft is 1.2 to
/// 1.5 m across inside a wall a foot thick; the browser version's
/// (`renderer/interiors/yard/well.js`) was 2.3 m across outside, a cistern's size.
const OUTER: f64 = 0.95;

/// Inside radius of the wall, in metres: a 1.3 m shaft.
const INNER: f64 = 0.65;

/// Height of the wall, in metres. Same value as in well.js: hip height, to lean on.
const WALL: f64 = 0.9;

/// Height of a course and length of a stone of the wall, about, in metres.
const STONE: (f64, f64) = (0.2, 0.36);

/// The coping: its height and how far it overhangs the wall each side, in metres.
const COPING: (f64, f64) = (0.1, 0.05);

/// How far below the wall's top the water stands, in metres. A well's water is far
/// down; this is as deep as the model is cut, and dark enough to read as depth.
const WATER_DOWN: f64 = 0.75;

/// How many sides the wall has up close.
const SIDES: usize = 32;

/// Side of the two posts, in metres. Same value as in well.js.
const POST: f64 = 0.14;

/// Height of the posts' tops, in metres. Same value as in well.js (2.2 m posts centred
/// at 1.6).
const POST_TOP: f64 = 2.7;

/// Height of the windlass's axle, in metres: chest height, to wind with both arms.
const AXLE: f64 = 1.45;

/// Radius of the windlass's drum, in metres: a turned log 8 in across, which takes up
/// 0.64 m of rope a turn.
const DRUM: f64 = 0.1;

/// Length of the crank's arm and of its handle, in metres.
const CRANK: (f64, f64) = (0.28, 0.25);

/// Radius of the crank's iron, in metres.
const CRANK_RADIUS: f64 = 0.015;

/// Radius of the rope, in metres.
const ROPE_RADIUS: f64 = 0.012;

/// How many turns of rope lie on the drum.
const TURNS: usize = 7;

/// The bucket: radius at its foot and its rim, and its height, in metres. A two-gallon
/// pail of oak staves.
const BUCKET: (f64, f64, f64) = (0.12, 0.15, 0.28);

/// Height of the bucket's foot, in metres: stood on the coping, ready to lower.
const BUCKET_AT: f64 = WALL;

/// How far east of the middle the bucket stands on the coping, in metres.
const BUCKET_ASIDE: f64 = 0.0;

/// Half the roof's span across the well and its rise, in metres: a 34° pitch.
const ROOF: (f64, f64) = (0.9, 0.6);

/// Half the roof's length along its ridge, in metres.
const ROOF_REACH: f64 = 1.25;

/// One shingle of the roof: width, length and thickness, in metres. Cleft oak
/// shingles are about 5 in by 14 in and half an inch thick.
const SHINGLES: (f64, f64, f64) = (0.13, 0.36, 0.014);

/// Width and depth of the roof's plate and ridge timbers, in metres.
const PLATE: (f64, f64) = (0.09, 0.07);

/// Colour of the water. Same value as in well.js.
const WATER: [u8; 3] = [0x1d, 0x3a, 0x4a];

/// Seed of the stones and the shingles. Any fixed number serves.
const SEED: u32 = 7_001;

/// Builds the well.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(GREY_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let timber = Paint::new(DARK_TIMBER, Surface::Wood);
  let sides = kit.sides(SIDES);
  let reach = OUTER - POST / 2.0;
  let middle = (OUTER + INNER) / 2.0;

  kit.collide(Collider::round(0.0, 0.0, OUTER, WALL));

  if kit.is_horizon() {
    kit.add(&cylinder(OUTER, WALL, sides), &stone, Shading::Soft);
  } else {
    let ring = |base: f64, height: f64, spread: f64, stone_length: f64| Coursing {
      length: TAU * middle,
      base,
      height,
      thickness: OUTER - INNER + 2.0 * spread,
      course: STONE.0.min(height),
      stone: stone_length,
      loops: true,
      segments: SIDES,
    };

    kit.coursed(
      &ring(0.0, WALL - COPING.0, 0.0, STONE.1),
      Coursing::round(middle),
      &stone,
      SEED,
    );
    kit.coursed(
      &ring(WALL - COPING.0, COPING.0, COPING.1, STONE.1 * 1.5),
      Coursing::round(middle),
      &stone,
      SEED + 1,
    );
    kit.add(
      &cylinder(INNER, WALL - WATER_DOWN, sides),
      &Paint::new(WATER, Surface::Water),
      Shading::Soft,
    );
  }

  for side in [-1.0, 1.0] {
    kit.timber_at(
      [POST, POST_TOP, POST],
      Vec3::new(side * reach, 0.0, 0.0),
      &timber,
    );
  }

  // The roof: a ridge piece on the posts, a plate at each eave, and two pitches.
  let (span, rise) = ROOF;
  let ridge = Vec3::Y * (POST_TOP + rise / 2.0);
  let pitch = Pitch {
    along: ROOF_REACH * 2.0,
    slope: span.hypot(rise),
    steep: rise.atan2(span),
    shingle: SHINGLES,
  };
  let shingle = Paint::new(SHINGLE, Surface::Wood);

  for side in [-1.0, 1.0] {
    kit.shingled(&pitch, &pitch.falling(ridge, side), &shingle, SEED + 2);

    if kit.is_close() {
      kit.timber_at(
        [ROOF_REACH * 2.0 - PLATE.0, PLATE.1, PLATE.0],
        Vec3::new(0.0, ridge.y - rise - PLATE.1, side * (span - PLATE.0)),
        &timber,
      );

      for end in [-1.0, 1.0] {
        // A rafter at each post, from the plate up to the ridge.
        kit.beam(
          Vec3::new(
            end * reach,
            ridge.y - rise - PLATE.1 / 2.0,
            side * (span - PLATE.0),
          ),
          Vec3::new(end * reach, ridge.y - PLATE.1 / 2.0, 0.0),
          PLATE.1,
          PLATE.0,
          &timber,
        );
      }
    }
  }

  if kit.is_horizon() {
    return kit.finish();
  }

  let wood = Paint::new(TIMBER, Surface::Wood);
  let iron = Paint::new(IRON, Surface::Metal);
  let rope = Paint::new(ROPE, Surface::Cloth);
  let axle = |x: f64| Vec3::new(x, AXLE, 0.0);
  let handle = axle(reach + POST) + Vec3::Y * -CRANK.0;

  kit.rod(
    (axle(-reach), DRUM),
    (axle(reach), DRUM),
    ROUND_SIDES,
    &wood,
  );
  if !kit.is_close() {
    let (foot, rim, height) = BUCKET;

    kit.drum(
      (foot, rim),
      height,
      Vec3::new(BUCKET_ASIDE, BUCKET_AT, (OUTER + INNER) / 2.0),
      ROUND_SIDES,
      &wood,
    );

    return kit.finish();
  }

  kit.rod(
    (axle(reach), CRANK_RADIUS),
    (axle(reach + POST), CRANK_RADIUS),
    THIN_SIDES,
    &iron,
  );
  kit.rod(
    (axle(reach + POST), CRANK_RADIUS),
    (handle, CRANK_RADIUS),
    THIN_SIDES,
    &iron,
  );
  kit.rod(
    (handle, CRANK_RADIUS * 1.6),
    (handle + Vec3::X * CRANK.1, CRANK_RADIUS * 1.6),
    ROUND_SIDES,
    &wood,
  );

  // The rope: its turns on the drum, and the fall down to the bucket's bail.
  if kit.is_near() {
    for turn in 0..TURNS {
      let x = (crate::number::real(turn) - crate::number::real(TURNS) / 2.0) * ROPE_RADIUS * 2.0;
      let frame = crate::math::Frame {
        x: Vec3::Y,
        y: Vec3::X,
        z: -Vec3::Z,
        origin: axle(x + BUCKET_ASIDE),
      };

      kit.place(
        torus(
          DRUM + ROPE_RADIUS,
          ROPE_RADIUS,
          kit.sides(ROUND_SIDES),
          THIN_SIDES,
        ),
        &frame,
        &rope,
        Shading::Soft,
      );
    }
  }

  let (foot, rim, height) = BUCKET;
  let stand = Vec3::new(BUCKET_ASIDE, BUCKET_AT, (OUTER + INNER) / 2.0);
  let bail = stand + Vec3::Y * (height + rim * 0.9);

  kit.rod(
    (axle(BUCKET_ASIDE) + Vec3::Z * DRUM, ROPE_RADIUS),
    (bail, ROPE_RADIUS),
    THIN_SIDES,
    &rope,
  );
  kit.add(
    &lathe(
      &[
        (foot, 0.0),
        (rim, height),
        (rim - 0.015, height),
        (foot - 0.012, 0.03),
        (0.0, 0.03),
      ],
      kit.sides(ROUND_SIDES + 4),
    )
    .moved(stand),
    // Its staves run up its sides.
    &wood.along(Vec3::Y),
    Shading::Soft,
  );

  if kit.is_near() {
    for share in [0.2, 0.8] {
      let radius = foot + (rim - foot) * share + 0.004;

      kit.add(
        &torus(radius, 0.006, kit.sides(ROUND_SIDES + 4), 4)
          .moved(stand + Vec3::Y * (height * share)),
        &iron,
        Shading::Soft,
      );
    }

    for side in [-1.0, 1.0] {
      kit.rod(
        (stand + Vec3::new(side * rim, height, 0.0), 0.005),
        (bail, 0.005),
        THIN_SIDES,
        &iron,
      );
    }
  }

  kit.finish()
}
