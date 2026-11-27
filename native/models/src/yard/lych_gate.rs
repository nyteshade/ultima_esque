//! A lych gate: a roofed gateway of oak on low stone walls, its two leaves standing
//! open.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::kit::{Boards, Coursing, Kit, Pitch};
use crate::landmark::palette::{DARK_TIMBER, FIELD_STONE, RAIL_BROWN, SHINGLE, STONE_MOTTLE};

/// Width of the way through between the posts, in metres: 6 ft, for a bier and its
/// bearers.
const WAY: f64 = 1.85;

/// How far apart the posts stand from front to back, in metres.
const DEPTH: f64 = 1.9;

/// Side of a post, in metres: 7 in oak.
const POST: f64 = 0.18;

/// Height of the low stone walls the posts stand on, and their thickness, in metres.
const PLINTH: (f64, f64) = (0.6, 0.4);

/// Height of the wall plates' top, in metres: headroom of 2.3 m under the tie beams.
const EAVES: f64 = 2.45;

/// Rise of the roof from the plates to the ridge, in metres: a pitch of about 45°,
/// as shingle and stone-slate roofs are laid.
const RISE: f64 = 1.25;

/// How far the roof overhangs the posts at the eaves and at the gables, in metres.
const OVERHANG: (f64, f64) = (0.35, 0.3);

/// Width and depth of the plates, ties and rafters, in metres.
const BEAM: (f64, f64) = (0.13, 0.15);

/// One shingle: width, length and thickness, in metres.
const SHINGLES: (f64, f64, f64) = (0.14, 0.4, 0.016);

/// Height of the gate leaves, in metres: boarded, chest high.
const LEAF: f64 = 1.15;

/// How far the leaves stand open, in radians from shut: swung back against the walls.
const OPEN: f64 = 1.45;

/// Seed of the stones and shingles. Any fixed number serves.
const SEED: u32 = 7_701;

/// Builds the lych gate, the way through running north and south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let oak = Paint::new(DARK_TIMBER, Surface::Wood);
  let stone = Paint::new(FIELD_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let aside = WAY / 2.0 + POST / 2.0;
  let span = aside + POST / 2.0 + OVERHANG.0;
  let ridge = Vec3::Y * (EAVES + RISE);
  // The ridge runs north and south, over the way; the pitches fall east and west.
  let quarter = std::f64::consts::FRAC_PI_2;
  let pitch = Pitch {
    along: DEPTH + POST + 2.0 * OVERHANG.1,
    slope: span.hypot(RISE),
    steep: RISE.atan2(span),
    shingle: SHINGLES,
  };

  for side in [-1.0, 1.0] {
    kit.collide(Collider::rect(
      side * aside,
      0.0,
      PLINTH.1 / 2.0,
      DEPTH / 2.0 + PLINTH.1 / 2.0,
      EAVES,
    ));
    kit.shingled(
      &pitch,
      &pitch
        .falling(Vec3::ZERO, side)
        .turned_y(quarter)
        .moved(ridge),
      &Paint::new(SHINGLE, Surface::Wood),
      SEED,
    );

    if kit.is_horizon() {
      kit.boxed([POST, EAVES, DEPTH], Vec3::X * (side * aside), &oak);

      continue;
    }

    kit.coursed(
      &Coursing {
        length: DEPTH + PLINTH.1,
        base: 0.0,
        height: PLINTH.0,
        thickness: PLINTH.1,
        course: 0.2,
        stone: 0.36,
        loops: false,
        segments: 1,
      },
      move |point| {
        Vec3::new(
          side * (aside + point.z),
          point.y,
          (point.x - (DEPTH + PLINTH.1) / 2.0) * -side,
        )
      },
      &stone,
      SEED + 1,
    );

    for end in [-1.0, 1.0] {
      kit.timber_at(
        [POST, EAVES - PLINTH.0 - BEAM.1, POST],
        Vec3::new(side * aside, PLINTH.0, end * DEPTH / 2.0),
        &oak,
      );
      // A curved brace is drawn straight: from the post up to the tie beam.
      kit.beam(
        Vec3::new(side * (aside - POST / 2.0), EAVES - 0.75, end * DEPTH / 2.0),
        Vec3::new(
          side * (aside - 0.6),
          EAVES - BEAM.1 / 2.0,
          end * DEPTH / 2.0,
        ),
        BEAM.0 * 0.6,
        BEAM.0 * 0.8,
        &oak,
      );
      // A rafter over each pair of posts.
      kit.beam(
        Vec3::new(side * span, EAVES - 0.1, end * DEPTH / 2.0),
        Vec3::new(0.0, EAVES + RISE - 0.16, end * DEPTH / 2.0),
        BEAM.0,
        BEAM.0,
        &oak,
      );
    }

    kit.timber_at(
      [BEAM.0, BEAM.1, DEPTH + POST + OVERHANG.1],
      Vec3::new(side * aside, EAVES - BEAM.1, 0.0),
      &oak,
    );
  }

  if kit.is_horizon() {
    return kit.finish();
  }

  for end in [-1.0, 1.0] {
    kit.timber_at(
      [2.0 * aside + POST, BEAM.1, BEAM.0],
      Vec3::new(0.0, EAVES - BEAM.1 * 2.0, end * DEPTH / 2.0),
      &oak,
    );
    kit.timber_at(
      [BEAM.0 * 0.8, RISE - 0.1, BEAM.0 * 0.8],
      Vec3::new(0.0, EAVES - BEAM.1, end * DEPTH / 2.0),
      &oak,
    );
  }

  // The two leaves, hung on the southern posts and swung back to the north.
  {
    for side in [-1.0, 1.0] {
      let width = WAY / 2.0 - 0.02;
      let hinge = Vec3::new(side * WAY / 2.0, 0.12, DEPTH / 2.0);
      let frame = Frame {
        x: Vec3::Y,
        y: Vec3::Z,
        z: Vec3::X * -side,
        origin: Vec3::new(0.0, LEAF / 2.0, 0.0) + Vec3::X * (-side * width / 2.0),
      }
      .turned_y(-side * OPEN)
      .moved(hinge);

      kit.boards(
        &Boards {
          width: LEAF,
          length: width,
          thickness: 0.03,
          board: LEAF,
          gap: 0.0,
        },
        &Frame::IDENTITY.then(&frame),
        &Paint::new(RAIL_BROWN, Surface::Wood),
        SEED + 2,
      );
    }
  }

  kit.finish()
}
