//! The boarded partition between two stalls.

use crate::math::Vec3;

use super::super::across::Across;
use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, wood};

/// Thickness of the partition over its posts, in metres: six-inch posts.
const POST: f64 = 0.15;

/// Height of the heel post at the open end of the stall, in metres: 1.5, over a
/// horse's back but under its eye, so it can see its neighbour's quarters.
const HEEL_HEIGHT: f64 = 1.5;

/// Height of the head post against the wall, in metres: 2.1, over a horse's head, so
/// two cannot bite across the mangers.
const HEAD_HEIGHT: f64 = 2.1;

/// Thickness of the kicking boards, in metres: two-inch oak, to take a shod hoof.
const BOARD: f64 = 0.05;

/// Height of one kicking board, in metres: nine-inch planks, laid along the stall.
const BOARD_HEIGHT: f64 = 0.23;

/// Height of the boarding, in metres: to the top of the heel post less its cap.
const BOARDED: f64 = 1.38;

/// How far the head end's upper boarding runs back from the head post, as a share of
/// the partition's length: the horses' heads are kept apart over the mangers only.
const HEAD_SHARE: f64 = 0.4;

/// The capping rail on the boards: its height, in metres.
const CAP: f64 = 0.06;

/// The room a stall partition `length` metres long takes.
pub(in crate::furniture) fn stall_partition_extent(length: f64) -> Extent {
  Extent::floor(length, POST, HEAD_HEIGHT)
}

/// A stall partition `length` metres long, its tall head post at its west end (against
/// the wall the horses face) and its heel post at its east: thick kicking boards laid
/// along it, a capping rail, and higher boarding at the head end.
pub(in crate::furniture) fn stall_partition(kit: &mut Kit, length: f64) {
  if kit.is_stand_in() {
    kit.block(&dark_wood(), [length, BOARDED + CAP, POST], Vec3::ZERO);

    return;
  }

  let post_x = (length - POST) / 2.0;
  let inner = length - POST * 2.0;

  kit.worn(
    &dark_wood(),
    [POST, HEAD_HEIGHT, POST],
    Vec3::new(-post_x, 0.0, 0.0),
  );
  kit.worn(
    &dark_wood(),
    [POST, HEEL_HEIGHT, POST],
    Vec3::new(post_x, 0.0, 0.0),
  );
  kit.planks(
    &wood(),
    [inner, BOARDED, BOARD],
    Vec3::ZERO,
    Across::Y,
    BOARD_HEIGHT,
  );
  kit.worn(&dark_wood(), [inner, CAP, BOARD * 2.0], Vec3::Y * BOARDED);

  let head = inner * HEAD_SHARE;
  let upper = HEAD_HEIGHT - BOARDED - CAP * 2.0;

  kit.planks(
    &wood(),
    [head, upper, BOARD],
    Vec3::new(-inner / 2.0 + head / 2.0, BOARDED + CAP, 0.0),
    Across::Y,
    BOARD_HEIGHT,
  );
  kit.worn(
    &dark_wood(),
    [head, CAP, BOARD * 2.0],
    Vec3::new(-inner / 2.0 + head / 2.0, HEAD_HEIGHT - CAP, 0.0),
  );
}
