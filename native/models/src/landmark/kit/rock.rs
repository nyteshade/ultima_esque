//! Rock: weathered boulders and bedded outcrops, cut finer or coarser with the level
//! and drawn as wide as the round they stand for.

use std::f64::consts::PI;

use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::shape::{ball, lump};

use crate::landmark::palette::{ROCK_SHADE, STONE_MOTTLE};

use super::kit::Kit;

/// How deeply a rock's surface is chipped, as a share of how lumpy it is: a quarter
/// gives a boulder with 0.2 of lump facets a twentieth of its radius deep, which catch
/// the light as broken stone does.
const CHIPPING: f64 = 0.25;

/// How many triangles each cut of a ball makes of one.
const QUARTERING: f64 = 4.0;

/// How far a bed of rock stands proud of the next, as a share of the rock's width
/// there.
const LEDGE: f64 = 0.035;

impl Kit {
  /// How many times to cut a ball finer when it is cut `near` times up close at stock
  /// quality: one fewer per level, and one more or fewer for each fourfold change of
  /// quality, since each cut makes four triangles of one.
  pub(crate) fn cuts(&self, near: u32) -> u32 {
    let finer = (self.detail().quality.ln() / QUARTERING.ln()).floor();
    let level = self.detail().cuts(near);

    if finer < 0.0 {
      level.saturating_sub(1)
    } else if finer >= 1.0 {
      level + 1
    } else {
      level
    }
  }

  /// Adds a weathered rock: a lump of `radius` metres cut `near_cuts` times up close and
  /// pushed out of round by `lumpiness` and chipped, then stretched and stood by `frame`.
  pub(crate) fn rock(
    &mut self,
    radius: f64,
    near_cuts: u32,
    lumpiness: f64,
    seed: u32,
    frame: &Frame,
    paint: &Paint,
  ) {
    let cuts = self.cuts(near_cuts);
    let shape = lump(radius * ball_fullness(cuts), cuts, lumpiness, seed)
      .roughened(Vec3::ZERO, lumpiness * CHIPPING, seed)
      .placed(frame);

    self.add(&shape, paint, Shading::Soft);
  }

  /// Adds a weathered rock as [`Kit::rock`] does, bedded in the ground: whatever of it
  /// would lie more than `sunk` metres under the ground is pressed flat at that depth,
  /// so a great boulder is not built far down where nobody sees it and its underside
  /// is the same at every level. Its sides are stepped in ledges `bedding` metres
  /// apart, as rock that lies in beds weathers.
  #[expect(
    clippy::too_many_arguments,
    reason = "a rock is its size, fineness, lumpiness, seed, place, bedding and paint"
  )]
  pub(crate) fn bedrock(
    &mut self,
    radius: f64,
    near_cuts: u32,
    lumpiness: f64,
    seed: u32,
    frame: &Frame,
    bedding: (f64, f64),
    paint: &Paint,
  ) {
    let (sunk, beds) = bedding;
    let middle = frame.origin;
    let cuts = self.cuts(near_cuts);
    let shape = lump(radius * ball_fullness(cuts), cuts, lumpiness, seed)
      .roughened(Vec3::ZERO, lumpiness * CHIPPING, seed)
      .placed(frame)
      .bent(|point| {
        // Each bed stands a little proud of the one above its upper edge.
        let ledge = 1.0 + LEDGE * (std::f64::consts::TAU * point.y / beds).sin();
        let out = Vec3::new(point.x - middle.x, 0.0, point.z - middle.z);

        Vec3::new(
          middle.x + out.x * ledge,
          point.y.max(-sunk),
          middle.z + out.z * ledge,
        )
      });

    self.add(&shape, paint, Shading::Soft);
  }
}

/// How much larger to draw a ball cut `cuts` times so that it is as wide, seen from
/// all round, as the round ball it stands for: its corners lie on the sphere and its
/// faces inside it, and a convex body's mean outline is a quarter of its surface. An
/// uncut ball (a twenty-sided one) is a seventh too narrow, one cut a fortieth: a heap
/// of coals or a cabbage would shrink where the levels change.
pub(crate) fn ball_fullness(cuts: u32) -> f64 {
  let shape = ball(1.0, cuts);
  let surface: f64 = shape
    .triangles
    .iter()
    .filter_map(|&[a, b, c]| {
      let corner = |at: u32| shape.points.get(usize::try_from(at).ok()?).copied();
      let (a, b, c) = (corner(a)?, corner(b)?, corner(c)?);

      Some((b - a).cross(c - a).length() / 2.0)
    })
    .sum();

  if surface > 0.0 {
    (4.0 * PI / surface).sqrt()
  } else {
    1.0
  }
}

/// The paint of natural rock of a colour: mottled, and darker underneath.
pub(crate) fn rock_paint(srgb: [u8; 3]) -> Paint {
  Paint::new(srgb, Surface::Stone)
    .mottled(STONE_MOTTLE)
    .shaded(ROCK_SHADE)
}
