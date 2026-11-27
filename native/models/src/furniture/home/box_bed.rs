//! A box bed: a bed shut in a panelled cupboard against the cold.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::math::{Frame, Vec3};
use crate::mesh::Shading;
use crate::model::MarkerKind;

use super::super::across::Across;
use super::super::extent::Extent;
use super::super::form::draped;
use super::super::kit::Kit;
use super::super::palette::{cloth, dark_wood, wood};
use super::super::piece::Piece;
use super::bedstead::{Bedstead, LYING_HEIGHT};

/// Length of the box along the wall, in metres: box beds are short, 1.9 m, since
/// their sleepers lay half sitting.
const LENGTH: f64 = 2.0;

/// Depth of the box from the wall, in metres.
const DEPTH: f64 = 1.05;

/// Height of the box, in metres: surviving Breton and Scots box beds stand 1.8 to 2 m.
const HEIGHT: f64 = 1.9;

/// Thickness of the box's posts and rails, in metres.
const FRAME: f64 = 0.07;

/// Thickness of its panels, in metres.
const PANEL: f64 = 0.02;

/// Width of one board of the panelling, in metres.
const BOARD_WIDTH: f64 = 0.2;

/// How far the bed inside is raised above a bed on the floor, in metres: over a locker.
const BED_LIFT: f64 = 0.2;

/// The opening in the front: how far its sill is above the floor, its height and its
/// share of the box's length, in metres and as a share.
const OPENING: (f64, f64, f64) = (0.62, 0.95, 0.6);

/// Height of the cornice along the top of the front, in metres.
const CORNICE: f64 = 0.09;

/// The share of the opening the drawn-back curtain still covers, at its west side.
const CURTAIN_SHARE: f64 = 0.3;

/// How deep the curtain's folds are, in metres.
const CURTAIN_FOLD: f64 = 0.025;

/// How many folds the gathered curtain hangs in.
const CURTAIN_FOLDS: f64 = 4.0;

/// Squares the curtain is cut into across and down, up close.
const CURTAIN_SQUARES: (usize, usize) = (16, 8);

/// The room a box bed takes.
pub(in crate::furniture) fn box_bed_extent() -> Extent {
  Extent::floor(LENGTH, DEPTH, HEIGHT)
}

/// A box bed standing along the wall to the north, its open side to the south: a
/// panelled box on a plinth with an opening in its front, a curtain of `curtain`
/// drawn back to one side, and inside it a bed made up with a blanket of `blanket`,
/// its head to the west.
pub(in crate::furniture) fn box_bed(
  kit: &mut Kit,
  piece: &Piece,
  blanket: [u8; 3],
  curtain: [u8; 3],
) {
  kit.mark(MarkerKind::Bed, Vec3::Y * (LYING_HEIGHT + BED_LIFT));

  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let (half_length, half_depth) = (LENGTH / 2.0, DEPTH / 2.0);
  let front = half_depth - FRAME / 2.0;

  for side in [-1.0, 1.0] {
    for end in [-1.0, 1.0] {
      kit.worn(
        &dark_wood(),
        [FRAME, HEIGHT, FRAME],
        Vec3::new(
          side * (half_length - FRAME / 2.0),
          0.0,
          end * (half_depth - FRAME / 2.0),
        ),
      );
    }

    // The two ends, boarded upright.
    kit.planks(
      &wood(),
      [PANEL, HEIGHT - FRAME, DEPTH - FRAME * 2.0],
      Vec3::new(side * (half_length - FRAME / 2.0), 0.0, 0.0),
      Across::Z,
      BOARD_WIDTH,
    );
  }

  let inner = LENGTH - FRAME * 2.0;

  kit.planks(
    &wood(),
    [inner, HEIGHT - FRAME, PANEL],
    Vec3::new(0.0, 0.0, -front),
    Across::X,
    BOARD_WIDTH,
  );
  kit.planks(
    &dark_wood(),
    [LENGTH, PANEL * 2.0, DEPTH],
    Vec3::Y * (HEIGHT - PANEL * 2.0),
    Across::Z,
    BOARD_WIDTH,
  );

  // The front: boarded below the sill and above the opening and each side of it.
  let (sill, opening_height, share) = OPENING;
  let opening = inner * share;
  let wing = (inner - opening) / 2.0;
  let head = sill + opening_height;

  kit.planks(
    &wood(),
    [inner, sill - FRAME, PANEL],
    Vec3::new(0.0, 0.0, front),
    Across::X,
    BOARD_WIDTH,
  );
  kit.planks(
    &wood(),
    [inner, HEIGHT - head - FRAME - CORNICE, PANEL],
    Vec3::new(0.0, head + FRAME, front),
    Across::X,
    BOARD_WIDTH,
  );

  for side in [-1.0, 1.0] {
    kit.planks(
      &wood(),
      [wing - FRAME / 2.0, opening_height, PANEL],
      Vec3::new(side * (opening + wing + FRAME / 2.0) / 2.0, sill, front),
      Across::X,
      BOARD_WIDTH,
    );
    kit.worn(
      &dark_wood(),
      [FRAME / 2.0, opening_height, FRAME / 2.0],
      Vec3::new(side * (opening + FRAME / 2.0) / 2.0, sill, front),
    );
  }

  for (y, height) in [
    (sill - FRAME, FRAME),
    (head, FRAME),
    (HEIGHT - CORNICE - PANEL * 2.0, CORNICE),
  ] {
    kit.worn(
      &dark_wood(),
      [inner, height, FRAME],
      Vec3::new(0.0, y, front),
    );
  }

  // The bed lies along the box, its head to the west.
  let lying = Frame::IDENTITY.turned_y(-FRAC_PI_2);

  kit.within(&lying, |kit| {
    Bedstead {
      size: (DEPTH - FRAME * 2.0 - PANEL, inner - PANEL),
      ends: (0.0, 0.0),
      lift: BED_LIFT,
      posts: false,
      pillows: 1,
      blanket,
    }
    .build(kit);
  });

  if kit.shows(CURTAIN_FOLD) {
    let width = opening * CURTAIN_SHARE;
    let (across, down) = (
      kit.detail.bands(CURTAIN_SQUARES.0),
      kit.detail.bands(CURTAIN_SQUARES.1),
    );
    let hung = draped(across, down, |u, v| {
      Vec3::new(
        -opening / 2.0 + width * u,
        head - opening_height * v,
        front - FRAME / 2.0 - CURTAIN_FOLD + (u * CURTAIN_FOLDS * TAU).sin() * CURTAIN_FOLD,
      )
    });

    kit.sheet(hung, &cloth(curtain), Shading::Soft);
  }
}
