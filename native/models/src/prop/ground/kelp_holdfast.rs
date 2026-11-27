//! The holdfast of a kelp and the rock it grips.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::number::real;
use crate::shape::{cone, lump, tube};

use super::dice::Dice;
use super::parts::Parts;

/// Colour of the holdfast. Same value as in kelp.js, browned.
const HOLDFAST: [u8; 3] = [0x5a, 0x4c, 0x2a];

/// Colour of the rock the holdfast grips: wet grey stone.
const ROCK: [u8; 3] = [0x62, 0x62, 0x5e];

/// Radius and height of the rock the kelp grows on, in metres, and how lumpy it is.
const ROCK_SIZE: (f64, f64, f64) = (0.36, 0.16, 0.25);

/// How many haptera the holdfast is drawn with up close, and the radius of each in
/// metres: a centimetre through, like fingers.
const HAPTERA: (usize, f64) = (18, 0.011);

/// Height of the top of the holdfast, in metres: a mound of branching root-like haptera
/// 20–40 cm across and nearly as high.
pub(super) const HOLDFAST_HEIGHT: f64 = 0.32;

/// Radius of the holdfast where it grips the rock, in metres.
pub(super) const HOLDFAST_RADIUS: f64 = 0.2;

/// Adds the rock and the holdfast gripping it: haptera like fingers running down from
/// where the stipes leave, or one cone from farther off.
pub(super) fn holdfast(parts: &mut Parts, dice: &mut Dice, detail: Detail, seed: u32) {
  let (radius, tall, lumps) = ROCK_SIZE;

  if detail.lod == Lod::Horizon {
    // On the horizon the rock and the holdfast are one low cone.
    parts.solid(
      cone(radius, HOLDFAST_HEIGHT, HORIZON_SIDES),
      Paint::new(ROCK, Surface::Stone),
      Shading::Soft,
      false,
    );

    return;
  }

  let rock = lump(radius, detail.cuts(ROCK_CUTS), lumps, seed)
    .placed(&Frame::IDENTITY.scaled(Vec3::new(1.0, tall / radius, 1.0)));
  let paint = Paint::new(HOLDFAST, Surface::Bark);
  let top = Vec3::Y * HOLDFAST_HEIGHT;

  parts.solid(
    rock,
    Paint::new(ROCK, Surface::Stone).shaded(ROCK_SHADE),
    Shading::Round,
    false,
  );

  if !detail.shows(HAPTERA.1 * 2.0) {
    // The haptera run down the mound from its crown: its fibres run up it.
    parts.solid(
      cone(HOLDFAST_RADIUS, HOLDFAST_HEIGHT, detail.sides(HAPTERA.0)),
      paint.along(Vec3::Y),
      Shading::Soft,
      false,
    );

    return;
  }

  for finger in 0..detail.sides(HAPTERA.0) {
    let turn = TAU * (real(finger) + dice.unit()) / real(detail.sides(HAPTERA.0));
    let out = Vec3::Z.turned_y(turn);
    let reach = HOLDFAST_RADIUS * dice.between(FINGER_REACH, 1.0);
    // Each finger leaves the crown level, arches out and comes down onto the rock.
    let path = [
      (top - Vec3::Y * HAPTERA.1, HAPTERA.1),
      (
        top + out * (reach * FINGER_KNEE) - Vec3::Y * (HOLDFAST_HEIGHT * FINGER_KNEE_DROP),
        HAPTERA.1,
      ),
      (
        out * reach + Vec3::Y * (tall * FINGER_FOOT),
        HAPTERA.1 * FINGER_TAPER,
      ),
    ];

    // A hapteron is fibrous along its length, like a root: its grain follows it from
    // the crown, over its knee and down to the rock, the way of the nearer of its two
    // runs at each point.
    let [(crown, _), (knee, _), (foot, _)] = path;
    let (upper, lower) = (knee - crown, foot - knee);

    parts.flowing_solid(
      tube(&path, detail.sides(FINGER_SIDES)),
      paint,
      Shading::Soft,
      false,
      move |point| {
        if (point - crown).length() < (point - foot).length() {
          upper
        } else {
          lower
        }
      },
    );
  }
}

/// How many times the rock's ball is cut up close: 320 triangles.
const ROCK_CUTS: u32 = 2;

/// How much darker the rock's underside is than its top.
const ROCK_SHADE: f64 = 0.3;

/// The nearest a finger of the holdfast comes down, as a share of the holdfast's radius.
const FINGER_REACH: f64 = 0.6;

/// How far out a finger has gone at its knee, as a share of its reach.
const FINGER_KNEE: f64 = 0.55;

/// How far a finger has dropped by its knee, as a share of the holdfast's height.
const FINGER_KNEE_DROP: f64 = 0.3;

/// How high on the rock a finger ends, as a share of the rock's height.
const FINGER_FOOT: f64 = 0.5;

/// How thin a finger is where it ends, as a share of its thickness.
const FINGER_TAPER: f64 = 0.6;

/// Sides round a finger of the holdfast up close.
const FINGER_SIDES: usize = 4;

/// Sides of the rock's stand-in on the horizon.
const HORIZON_SIDES: usize = 4;
