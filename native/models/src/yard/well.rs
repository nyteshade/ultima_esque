//! A stone well under a small roof, with a windlass.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::shape::{cylinder, frustum, lathe, prism};

use crate::landmark::kit::{Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{DARK_TIMBER, GREY_STONE, ROPE, STONE_MOTTLE, TIMBER};

/// Outside radius of the well's wall, in metres. A dug village well's shaft is 1.2 to
/// 1.5 m across inside a wall a foot thick; the browser version's
/// (`renderer/interiors/yard/well.js`) was 2.3 m across outside, a cistern's size.
const OUTER: f64 = 0.95;

/// Inside radius of the wall, in metres: a 1.3 m shaft.
const INNER: f64 = 0.65;

/// Height of the wall, in metres. Same value as in well.js: hip height, to lean on.
const WALL: f64 = 0.9;

/// How far the coping stones overhang the wall each side, in metres.
const COPING: f64 = 0.05;

/// Thickness of the coping, in metres.
const COPING_HEIGHT: f64 = 0.1;

/// How far below the wall's top the water stands, in metres. A well's water is far
/// down; this is as deep as the model is cut, and dark enough to read as depth.
const WATER_DOWN: f64 = 0.75;

/// How many sides the wall has up close.
const SIDES: usize = 24;

/// Side of the two posts, in metres. Same value as in well.js.
const POST: f64 = 0.14;

/// Height of the posts' tops, in metres. Same value as in well.js (2.2 m posts centred
/// at 1.6).
const POST_TOP: f64 = 2.7;

/// Height of the windlass's axle, in metres: chest height, to wind with both arms.
const AXLE: f64 = 1.45;

/// Radius of the windlass's drum, in metres.
const DRUM: f64 = 0.08;

/// Length of the crank's arm and of its handle, in metres.
const CRANK: (f64, f64) = (0.28, 0.25);

/// Radius of the crank's iron, in metres.
const CRANK_RADIUS: f64 = 0.015;

/// Radius of the rope, in metres.
const ROPE_RADIUS: f64 = 0.012;

/// The bucket: radius at its foot and its rim, and its height, in metres. A two-gallon
/// pail.
const BUCKET: (f64, f64, f64) = (0.12, 0.15, 0.28);

/// Height of the bucket's foot, in metres: hung just above the coping.
const BUCKET_AT: f64 = 1.05;

/// Half the roof's span across the well and its rise, in metres: a 34° pitch.
const ROOF: (f64, f64) = (0.9, 0.6);

/// Half the roof's length along its ridge, in metres.
const ROOF_REACH: f64 = 1.25;

/// Thickness of the roof's boards, in metres.
const ROOF_THICKNESS: f64 = 0.04;

/// Colour of the roof. Same value as in well.js.
const ROOF_COLOR: [u8; 3] = [0x7a, 0x3a, 0x2c];

/// Colour of the water. Same value as in well.js.
const WATER: [u8; 3] = [0x1d, 0x3a, 0x4a];

/// Builds the well.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(GREY_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let timber = Paint::new(DARK_TIMBER, Surface::Wood);
  let sides = kit.sides(SIDES);
  let reach = OUTER - POST / 2.0;

  kit.collide(Collider::round(0.0, 0.0, OUTER, WALL));

  if kit.is_horizon() {
    kit.add(&cylinder(OUTER, WALL, sides), &stone, Shading::Soft);
  } else {
    let (lip, top) = (OUTER + COPING, WALL - COPING_HEIGHT);
    let wall = [
      (OUTER, 0.0),
      (OUTER, top),
      (lip, top),
      (lip, WALL),
      (INNER - COPING, WALL),
      (INNER - COPING, top),
      (INNER, top),
      (INNER, 0.0),
      (OUTER, 0.0),
    ];

    kit.add(&lathe(&wall, sides), &stone, Shading::Soft);
    kit.add(
      &cylinder(INNER, WALL - WATER_DOWN, sides),
      &Paint::new(WATER, Surface::Water),
      Shading::Soft,
    );
  }

  for side in [-1.0, 1.0] {
    kit.boxed(
      [POST, POST_TOP, POST],
      Vec3::new(side * reach, 0.0, 0.0),
      &timber,
    );
  }

  // The roof: two boards meeting at a ridge that runs from post to post.
  let (span, rise) = ROOF;
  let lift = ROOF_THICKNESS / (rise / span).atan().cos();
  let chevron = [
    (-span, 0.0),
    (0.0, rise),
    (span, 0.0),
    (span, lift),
    (0.0, rise + lift),
    (-span, lift),
  ];
  // A prism carried along +x has its side axis along -z; the chevron is the same both
  // ways round.
  let ridge = Vec3::new(ROOF_REACH, POST_TOP - rise / 2.0, 0.0);

  kit.add(
    &prism(&chevron, Vec3::new(-ridge.x, ridge.y, 0.0), ridge, Vec3::Y),
    &Paint::new(ROOF_COLOR, Surface::Wood),
    Shading::Flat,
  );

  if !kit.is_close() {
    return kit.finish();
  }

  let wood = Paint::new(TIMBER, Surface::Wood);
  let iron = Paint::new(crate::landmark::palette::IRON, Surface::Metal);
  let axle = |x: f64| Vec3::new(x, AXLE, 0.0);
  let handle = axle(reach + POST) + Vec3::Y * -CRANK.0;

  kit.rod(
    (axle(-reach), DRUM),
    (axle(reach), DRUM),
    ROUND_SIDES,
    &wood,
  );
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
    (handle, CRANK_RADIUS),
    (handle + Vec3::X * CRANK.1, CRANK_RADIUS),
    THIN_SIDES,
    &iron,
  );

  let (foot, rim, height) = BUCKET;
  let hook = Vec3::new(0.0, BUCKET_AT + height, 0.0);

  kit.rod(
    (hook, ROPE_RADIUS),
    (axle(0.0), ROPE_RADIUS),
    THIN_SIDES,
    &Paint::new(ROPE, Surface::Cloth),
  );
  kit.add(
    &frustum(foot, rim, height, kit.sides(ROUND_SIDES)).moved(Vec3::Y * BUCKET_AT),
    &wood,
    Shading::Soft,
  );
  kit.finish()
}
