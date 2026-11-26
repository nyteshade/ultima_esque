//! A scarecrow: a post and a crossbar dressed in a ragged smock.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::shape::{cone, cylinder, lathe, quad_sheet};

use super::kit::{Kit, THIN_SIDES};
use super::palette::{POST_BROWN, STRAW};

/// Height of the post, in metres. Same value as in `renderer/models/scarecrow.js`: with
/// the hat the scarecrow stands 2.1 m, a tall man with his arms out.
const POST_HEIGHT: f64 = 2.0;

/// Radius of the post, in metres. Same value as in scarecrow.js.
const POST_RADIUS: f64 = 0.05;

/// Height of the crossbar, in metres. Same value as in scarecrow.js: shoulder height.
const ARMS_HEIGHT: f64 = 1.42;

/// Half the length of the crossbar, in metres. Same value as in scarecrow.js.
const ARMS_REACH: f64 = 0.8;

/// Radius of the crossbar, in metres. Same value as in scarecrow.js.
const ARMS_RADIUS: f64 = 0.03;

/// Radius of a sleeve, in metres: cloth hanging loose round the bar. scarecrow.js has a
/// 0.2 by 0.18 box.
const SLEEVE_RADIUS: f64 = 0.09;

/// How far along the crossbar each sleeve reaches, in metres. Same value as half the
/// sleeves' 1.36 in scarecrow.js.
const SLEEVE_REACH: f64 = 0.68;

/// Height of the smock's hem, in metres. Same value as in scarecrow.js (1.2 - 0.35).
const HEM_HEIGHT: f64 = 0.85;

/// Radius of the smock at its hem, in metres. Half the 0.5 m width in scarecrow.js.
const HEM_RADIUS: f64 = 0.27;

/// Radius of the smock at the shoulders, in metres.
const SHOULDER_RADIUS: f64 = 0.2;

/// Height of the middle of the sack head, in metres. Same value as in scarecrow.js.
const HEAD_HEIGHT: f64 = 1.74;

/// Radius of the head, in metres. Same value as in scarecrow.js.
const HEAD_RADIUS: f64 = 0.15;

/// How much taller than wide the head is. Same value as in scarecrow.js.
const HEAD_STRETCH: f64 = 1.15;

/// Height of the hat's brim, in metres. Same value as in scarecrow.js.
const BRIM_HEIGHT: f64 = 1.85;

/// Radius of the hat's brim, in metres. Same value as in scarecrow.js.
const BRIM_RADIUS: f64 = 0.31;

/// Thickness of the brim, in metres. Same value as in scarecrow.js.
const BRIM_THICKNESS: f64 = 0.03;

/// Radius of the hat's crown, in metres. Same value as in scarecrow.js.
const CROWN_RADIUS: f64 = 0.16;

/// Height of the hat's crown, in metres. Same value as in scarecrow.js.
const CROWN_HEIGHT: f64 = 0.2;

/// How many rags hang from the hem.
const RAGS: usize = 9;

/// Length of the longest rag, in metres.
const RAG_LENGTH: f64 = 0.3;

/// How many times the sack head's surface is cut finer up close.
const HEAD_CUTS: u32 = 2;

/// How far the stuffed sack is out of round, as a share.
const HEAD_LUMPINESS: f64 = 0.08;

/// Seed of the sack head's shape. Any fixed number serves.
const HEAD_SEED: u32 = 31;

/// How much darker the rags are than the smock: frayed and weathered.
const RAG_TONE: f64 = 0.85;

/// Width of a rag, as a share of the hem's radius.
const RAG_WIDTH: f64 = 0.6;

/// How far a rag's foot hangs out from the hem, in metres.
const RAG_FLARE: f64 = 0.03;

/// The stride the rags' lengths are taken in round the hem, so neighbours differ.
const RAG_STRIDE: usize = 5;

/// A half: where a rag's top is hung from, as a share of its width.
const HALF: f64 = 0.5;

/// How many straws stick out of each cuff. Same value as in scarecrow.js.
const STRAWS: usize = 3;

/// Length of a straw, in metres. Same value as in scarecrow.js.
const STRAW_LENGTH: f64 = 0.3;

/// Radius of a straw, in metres. Same value as in scarecrow.js.
const STRAW_RADIUS: f64 = 0.012;

/// How far the straws of a cuff fan apart, in metres at their tips.
const STRAW_FAN: f64 = 0.12;

/// How many sides the round parts have up close.
const SIDES: usize = 12;

/// How much of the wind the smock's rags take, 0–1: loose cloth pinned at the top.
const RAG_WIND: f64 = 0.7;

/// Colour of the smock. Same value as in scarecrow.js.
const SMOCK: [u8; 3] = [0x6f, 0x6a, 0x8a];

/// Colour of the sack head. Same value as in scarecrow.js.
const SACK: [u8; 3] = [0xc9, 0xb5, 0x8a];

/// Builds the scarecrow, facing south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let post = Paint::new(POST_BROWN, Surface::Bark);
  let smock = Paint::new(SMOCK, Surface::Cloth);
  let straw = Paint::new(STRAW, Surface::Thatch);
  let sides = kit.sides(SIDES);
  let arm = |reach: f64| Vec3::new(reach, ARMS_HEIGHT, 0.0);

  kit.drum(
    (POST_RADIUS, POST_RADIUS),
    POST_HEIGHT,
    Vec3::ZERO,
    SIDES,
    &post,
  );
  kit.collide(Collider::round(0.0, 0.0, POST_RADIUS * 2.0, POST_HEIGHT));

  if kit.is_horizon() {
    // From the horizon: the post, and the smock as a cross of cloth.
    let across = [SLEEVE_REACH * 2.0, SLEEVE_RADIUS * 2.0, SLEEVE_RADIUS * 2.0];
    let body = [HEM_RADIUS * 2.0, ARMS_HEIGHT - HEM_HEIGHT, SHOULDER_RADIUS];

    kit.boxed(across, Vec3::Y * (ARMS_HEIGHT - SLEEVE_RADIUS), &smock);
    kit.boxed(body, Vec3::Y * HEM_HEIGHT, &smock);

    return kit.finish();
  }

  // The smock: a loose tube from hem to shoulders, closed over the top.
  kit.add(
    &lathe(
      &[
        (HEM_RADIUS, HEM_HEIGHT),
        (SHOULDER_RADIUS, ARMS_HEIGHT),
        (SHOULDER_RADIUS / 2.0, ARMS_HEIGHT + SLEEVE_RADIUS),
      ],
      sides,
    ),
    &smock,
    Shading::Soft,
  );
  kit.rod(
    (arm(-SLEEVE_REACH), SLEEVE_RADIUS),
    (arm(SLEEVE_REACH), SLEEVE_RADIUS),
    SIDES,
    &smock,
  );

  let head = Frame::IDENTITY
    .scaled(Vec3::new(1.0, HEAD_STRETCH, 1.0))
    .moved(Vec3::Y * HEAD_HEIGHT);

  kit.rock(
    HEAD_RADIUS,
    HEAD_CUTS,
    HEAD_LUMPINESS,
    HEAD_SEED,
    &head,
    &Paint::new(SACK, Surface::Cloth),
  );
  kit.add(
    &cylinder(BRIM_RADIUS, BRIM_THICKNESS, sides).moved(Vec3::Y * BRIM_HEIGHT),
    &straw,
    Shading::Soft,
  );
  kit.add(
    &cone(CROWN_RADIUS, CROWN_HEIGHT, sides).moved(Vec3::Y * (BRIM_HEIGHT + BRIM_THICKNESS)),
    &straw,
    Shading::Soft,
  );

  if !kit.shows(STRAW_RADIUS * 2.0) && !kit.shows(ARMS_RADIUS) {
    return kit.finish();
  }

  kit.rod(
    (arm(-ARMS_REACH), ARMS_RADIUS),
    (arm(ARMS_REACH), ARMS_RADIUS),
    THIN_SIDES,
    &post,
  );

  if kit.detail().is_near() {
    let cloth = smock.blown(Wind::Even(RAG_WIND)).toned(RAG_TONE);

    for rag in 0..RAGS {
      let turn = std::f64::consts::TAU * real(rag) / real(RAGS);
      let out = Vec3::Z.turned_y(turn);
      let across = Vec3::Y.cross(out) * (HEM_RADIUS * RAG_WIDTH);
      let length = RAG_LENGTH * (1.0 + real(rag * RAG_STRIDE % RAGS) / real(RAGS)) / 2.0;
      let top = out * HEM_RADIUS + Vec3::Y * HEM_HEIGHT - across * HALF;

      kit.sheet(
        &quad_sheet(top, across, out * RAG_FLARE - Vec3::Y * length),
        &cloth,
      );
    }

    for side in [-1.0, 1.0] {
      for at in 0..STRAWS {
        let fan = (real(at) - 1.0) * STRAW_FAN;
        let tip = arm(side * (ARMS_REACH + STRAW_LENGTH)) + Vec3::new(0.0, fan, fan / 2.0);

        kit.rod(
          (arm(side * SLEEVE_REACH), STRAW_RADIUS),
          (tip, STRAW_RADIUS),
          THIN_SIDES,
          &straw,
        );
      }
    }
  }

  kit.finish()
}
