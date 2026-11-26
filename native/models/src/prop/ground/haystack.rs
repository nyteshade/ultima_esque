//! A haystack: `haystack_a`.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::prop::{Prop, PropSize};
use crate::shape::{Shape, cylinder, lathe, scatter};

use super::dice::Dice;
use super::parts::Parts;

/// The size of the haystack. A stack built by hand round a pole stands 2–4.5 m to the
/// pole's top; 3.0 m at the catalog's 0.8–1.2 gives 2.4–3.6 m. Same proportions as
/// `haystack_a` in `renderer/models/props/index.js`, which stood 2.76 m on a radius of
/// 1.15 m.
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 3.0,
  real_range: (2.0, 4.5),
  catalog_scale: (0.8, 1.2),
};

/// Radius of what the game's collision takes the stack for, in metres at scale 1. Same
/// value as `haystack` in `GIRTH` in `renderer/prop-colliders.js`.
const GIRTH: f64 = 1.0;

/// Colour of the hay. Same value as in `renderer/models/props/haystack.js`.
const HAY: [u8; 3] = [0xcd, 0xb4, 0x5e];

/// Colour of the thatched cap. Same value as in haystack.js.
const THATCH: [u8; 3] = [0xb8, 0x9f, 0x4e];

/// Colour of the pole. Same value as in haystack.js.
const POLE: [u8; 3] = [0x5a, 0x46, 0x30];

/// Radius of the stack's foot, in metres: just inside the collision's circle, since a
/// stack is narrowest where it stands. Same proportion to the eave as haystack.js's
/// 0.92 to 1.06.
const FOOT_RADIUS: f64 = 0.98;

/// Radius of the stack under its cap, in metres: it is built to lean out, so rain
/// dripping from the cap falls clear of the foot.
const SHOULDER_RADIUS: f64 = 1.12;

/// Height of the body to the eave, as a share of the stack's height.
const BODY_SHARE: f64 = 0.42;

/// How far the cap's lowest course hangs out past the body, in metres.
const EAVE: f64 = 0.12;

/// Height of the top of the cap, as a share of the stack's height; the pole stands over
/// it. Same proportion as haystack.js, whose cap ended at 2.0 of 2.4 radii.
const CAP_SHARE: f64 = 0.86;

/// Courses of thatch on the cap up close.
const COURSES: usize = 9;

/// How far each course's lower edge stands out over the one below, in metres: the
/// thickness of a laid bundle's butt end.
const COURSE_STEP: f64 = 0.08;

/// How far a course's lower edge hangs below where it leaves the one beneath, in metres.
const COURSE_DROP: f64 = 0.05;

/// Radius of the cap at its top, where it is bound to the pole, in metres.
const BINDING_RADIUS: f64 = 0.07;

/// Radius of the pole, in metres. Same value as in haystack.js.
const POLE_RADIUS: f64 = 0.03;

/// Sides round the stack up close.
const SIDES: usize = 28;

/// Sides of the pole up close.
const POLE_SIDES: usize = 5;

/// How far the hay's surface wanders in and out, as a share of its radius. Same value
/// as the `rough` of 0.12 in haystack.js, halved because the courses already break the
/// outline.
const RAGGED: f64 = 0.06;

/// Straws hanging from the eave up close.
const FRINGE: usize = 56;

/// Length of a hanging straw, in metres.
const STRAW_LENGTH: f64 = 0.16;

/// Width of a hanging wisp of straw, in metres.
const STRAW_WIDTH: f64 = 0.05;

/// How far the foot goes below the ground, in metres. Twice the 0.05 m every prop was
/// sunk by in `renderer/chunk-props.js`.
const SUNK: f64 = 0.1;

/// How much darker the underside is. Same value as the `shade` in haystack.js.
const UNDERSIDE: f64 = 0.25;

/// Sets a haystack's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 1103;

/// The shape pushed in and out round its outline, keeping the points on the pole's line
/// where they are. The push is a slow wave round the stack (three waves of differing
/// length, started at `phases`), so every point at one bearing moves alike and the
/// courses of the cap stay lapped over one another; each point then moves a little on
/// its own, which is the stray straw.
fn ragged(shape: Shape, phases: [f64; 3], seed: u32) -> Shape {
  shape.bent(|point| {
    let bearing = point.z.atan2(point.x);
    let wave: f64 = WAVES
      .iter()
      .zip(phases)
      .map(|(&(lobes, share), phase)| share * (lobes * bearing + phase).sin())
      .sum();
    let push = 1.0 + RAGGED * wave + STRAY * scatter(point, seed);

    Vec3::new(point.x * push, point.y, point.z * push)
  })
}

/// The three waves a stack's outline wanders by: how many times each goes round the
/// stack, and its share of the whole wander. Whole numbers of lobes, so the outline
/// closes on itself.
const WAVES: [(f64, f64); 3] = [(2.0, 0.5), (3.0, 0.3), (7.0, 0.2)];

/// How far each point wanders on its own, as a share of its radius: a centimetre or two
/// of stray straw, less than a course stands out by, so no course is pushed through
/// the one over it.
const STRAY: f64 = 0.015;

/// A haystack: a drum of hay leaning out to its shoulder, under a cap of thatch laid in
/// courses round a pole.
pub(super) fn haystack(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height;
  let (eave, cap_top) = (height * BODY_SHARE, height * CAP_SHARE);
  let sides = if detail.lod == Lod::Horizon {
    HORIZON_SIDES
  } else {
    detail.sides(SIDES)
  };
  let courses = if detail.lod == Lod::Horizon {
    1
  } else {
    detail.bands(COURSES)
  };
  let lean = dice.between(-BODY_LEAN, BODY_LEAN);
  let seed = prop.seed();
  let phases = [dice.angle(), dice.angle(), dice.angle()];
  let hay = Paint::new(HAY, Surface::Thatch).shaded(UNDERSIDE);
  let body = lathe(
    &[
      (FOOT_RADIUS, -SUNK),
      (FOOT_RADIUS * (1.0 + lean), eave * 0.5),
      (SHOULDER_RADIUS, eave),
    ],
    sides,
  );
  // Each course runs up and in, then its neighbour's lower edge stands out over it.
  let mut profile = vec![(SHOULDER_RADIUS + EAVE, eave - COURSE_DROP)];
  let lip = SHOULDER_RADIUS + EAVE;

  for course in 1..=courses {
    let share = real(course) / real(courses);
    let radius = lip + (BINDING_RADIUS - lip) * share;
    let level = eave + (cap_top - eave) * share;

    profile.push((radius, level));

    if course < courses && detail.shows(COURSE_STEP) {
      profile.push((radius + COURSE_STEP, level - COURSE_DROP));
    }
  }

  let cap = lathe(&profile, sides);
  let pole = cylinder(
    POLE_RADIUS,
    height - cap_top + POLE_RADIUS,
    detail.sides(POLE_SIDES),
  )
  .moved(Vec3::new(0.0, cap_top - POLE_RADIUS, 0.0));

  parts.solid(ragged(body, phases, seed), hay, Shading::Soft, false);
  parts.solid(
    ragged(cap, phases, seed),
    Paint::new(THATCH, Surface::Thatch).shaded(UNDERSIDE),
    Shading::Soft,
    false,
  );

  // The pole is the stack's top at every distance, so it is always there.
  parts.solid(pole, Paint::new(POLE, Surface::Wood), Shading::Soft, false);

  if detail.is_near() {
    let mut fringe = Shape::new();

    for straw in 0..detail.count(FRINGE) {
      let turn = TAU * (real(straw) + dice.unit()) / real(FRINGE);
      let out = Vec3::new(turn.cos(), 0.0, turn.sin());
      let along = Vec3::new(-turn.sin(), 0.0, turn.cos());
      let root = out * lip + Vec3::Y * (eave - COURSE_DROP);
      let a = fringe.point(root - along * (STRAW_WIDTH / 2.0));
      let b = fringe.point(root + along * (STRAW_WIDTH / 2.0));
      let tip = fringe.point(
        root - Vec3::Y * (STRAW_LENGTH * dice.between(SHORTEST_STRAW, 1.0)) + out * STRAW_SPLAY,
      );

      fringe.triangle(a, b, tip);
    }

    parts.sheet(fringe, hay, false);
  }

  let mut model = parts.built(height);

  model
    .colliders
    .push(Collider::round(0.0, 0.0, GIRTH, height));
  model
}

/// Sides of the stand-in on the horizon.
const HORIZON_SIDES: usize = 4;

/// How far the body's waist is pushed in or out from one stack to the next, as a share
/// of its radius: a stack settles unevenly.
const BODY_LEAN: f64 = 0.03;

/// The shortest hanging straw, as a share of the longest.
const SHORTEST_STRAW: f64 = 0.5;

/// How far a hanging straw's tip stands out from the eave, in metres.
const STRAW_SPLAY: f64 = 0.02;
