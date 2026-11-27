//! A signpost: a post with a pointing board for each road that leaves.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::{cone, prism};

use super::kit::{Chance, Kit, rock_paint};
use super::palette::{FIELD_STONE, IRON, POST_BROWN};

/// Height of the post, in metres. Same value as in `renderer/models/signpost.js`: a
/// fingerpost's boards are read from horseback, above head height.
const POST_HEIGHT: f64 = 2.5;

/// Radius of the post at the ground, in metres. Same value as in signpost.js.
const POST_FOOT: f64 = 0.08;

/// Radius of the post at its top, in metres. Same value as in signpost.js.
const POST_TOP: f64 = 0.06;

/// Radius of the post's pointed cap, in metres. Same value as in signpost.js.
const CAP_RADIUS: f64 = 0.1;

/// Height of the cap, in metres. Same value as in signpost.js.
const CAP_HEIGHT: f64 = 0.16;

/// How many sides the post has up close.
const POST_SIDES: usize = 10;

/// Height of the middle of the top board, in metres. Same value as in signpost.js.
const TOP_BOARD: f64 = 2.2;

/// How far each board sits below the one before, in metres. Same value as in
/// signpost.js.
const BOARD_STEP: f64 = 0.32;

/// Length of a board, in metres. Same value as in signpost.js.
const BOARD_LENGTH: f64 = 1.15;

/// Height of a board, in metres. Same value as in signpost.js.
const BOARD_HEIGHT: f64 = 0.26;

/// Thickness of a board, in metres: an inch-and-a-half plank. (signpost.js has 0.07,
/// which is a railway sleeper.)
const BOARD_THICKNESS: f64 = 0.04;

/// How far a board's middle is from the post, in metres. Same value as in signpost.js.
const BOARD_REACH: f64 = 0.6;

/// How much of a board's length its pointed end takes, in metres: half its height, a
/// square-cut arrow point.
const POINT_LENGTH: f64 = BOARD_HEIGHT / 2.0;

/// Colour of the boards. Same value as in signpost.js.
const BOARD_PAINT: [u8; 3] = [0xd9, 0xc9, 0xa0];

/// How many stones wedge the post's foot, and the radius of one, in metres.
const PACKING: (usize, f64) = (4, 0.11);

/// Seed of the packing stones. Any fixed number serves.
const SEED: u32 = 2_801;

/// Builds a signpost with a board for each of `ways`.
pub(super) fn build(ways: [Option<f64>; 4], detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let post = Paint::new(POST_BROWN, Surface::Bark);
  let board = Paint::new(BOARD_PAINT, Surface::Wood);
  let (half, tall) = (BOARD_LENGTH / 2.0, BOARD_HEIGHT / 2.0);
  // A board seen from its face: square at the post end, pointed the way it shows.
  let outline = [
    (-half, -tall),
    (half - POINT_LENGTH, -tall),
    (half, 0.0),
    (half - POINT_LENGTH, tall),
    (-half, tall),
  ];

  kit.drum(
    (POST_FOOT, POST_TOP),
    POST_HEIGHT,
    Vec3::ZERO,
    POST_SIDES,
    &post,
  );

  if kit.shows(CAP_HEIGHT) {
    let cap = cone(CAP_RADIUS, CAP_HEIGHT, kit.sides(POST_SIDES)).moved(Vec3::Y * POST_HEIGHT);

    kit.add(&cap, &post, Shading::Soft);
  }

  for (at, way) in ways.into_iter().flatten().enumerate() {
    let toward = Vec3::Z.turned_y(way);
    // The board's face looks square to the way it points.
    let through = toward.cross(Vec3::Y);
    let middle = toward * BOARD_REACH + Vec3::Y * (TOP_BOARD - real(at) * BOARD_STEP);
    let shape = prism(
      &outline,
      middle - through * (BOARD_THICKNESS / 2.0),
      middle + through * (BOARD_THICKNESS / 2.0),
      Vec3::Y,
    );

    kit.add(&shape, &board, Shading::Flat);
  }

  if !kit.is_horizon() {
    // The stones the post is wedged with, and an iron strap round each board's root.
    let mut chance = Chance::new(SEED, 0);

    for stone in 0..PACKING.0 {
      let turn = std::f64::consts::TAU * real(stone) / real(PACKING.0) + chance.about(0.4);
      let frame = Frame::IDENTITY
        .scaled(Vec3::new(1.0, 0.6, 0.8))
        .turned_y(chance.angle())
        .moved(Vec3::new(turn.cos(), 0.15, turn.sin()) * (POST_FOOT + PACKING.1 * 0.7));

      kit.rock(
        PACKING.1 * chance.between(0.7, 1.2),
        2,
        0.25,
        chance.seed(),
        &frame,
        &rock_paint(FIELD_STONE),
      );
    }

    for (at, _) in ways.into_iter().flatten().enumerate() {
      kit.add(
        &crate::shape::torus(POST_TOP + 0.012, 0.012, kit.sides(POST_SIDES), 4)
          .moved(Vec3::Y * (TOP_BOARD - real(at) * BOARD_STEP)),
        &Paint::new(IRON, Surface::Metal),
        Shading::Soft,
      );
    }
  }

  kit.collide(Collider::round(0.0, 0.0, POST_FOOT, POST_HEIGHT));
  kit.finish()
}
