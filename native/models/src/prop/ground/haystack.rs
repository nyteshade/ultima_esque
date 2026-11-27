//! A haystack: `haystack_a`.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::prop::{Prop, PropSize};
use crate::shape::{Shape, cylinder, lathe, scatter, torus, tube};

use super::dice::Dice;
use super::haystack_straw::{fringe, straw_ends};
use super::parts::Parts;

/// The size of the haystack: a round rick as a medieval household built it, hay forked
/// up round a pole on a staddle of logs that keeps it off the wet ground, swelling to a
/// shoulder so the rain drips clear, and topped with a cap of thatch roped down. Such a
/// rick stands 2–4.5 m to the pole's top; 3.0 m at the catalog's 0.8–1.2 gives
/// 2.4–3.6 m. Same proportions as `haystack_a` in `renderer/models/props/index.js`,
/// which stood 2.76 m on a radius of 1.15 m.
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
const SHOULDER_RADIUS: f64 = 1.16;

/// Height of the body to the eave, as a share of the stack's height.
const BODY_SHARE: f64 = 0.42;

/// How far the cap's lowest course hangs out past the body, in metres.
const EAVE: f64 = 0.12;

/// Height of the top of the cap, as a share of the stack's height; the pole stands over
/// it. Same proportion as haystack.js, whose cap ended at 2.0 of 2.4 radii.
const CAP_SHARE: f64 = 0.86;

/// Courses of thatch on the cap up close.
const COURSES: usize = 11;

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
const SIDES: usize = 48;

/// Sides of the pole up close.
const POLE_SIDES: usize = 5;

/// How far the hay's surface wanders in and out, as a share of its radius. Same value
/// as the `rough` of 0.12 in haystack.js, halved because the courses already break the
/// outline.
const RAGGED: f64 = 0.06;

/// Straws hanging from the eave up close.
const FRINGE: usize = 420;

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
  // The body swells from its foot to its shoulder as a barrel does, leaning out.
  let bands = detail.bands(BODY_BANDS);
  let waist = FOOT_RADIUS * (1.0 + lean);
  let mut side = vec![(FOOT_RADIUS * FOOT_TUCK, STADDLE_HEIGHT - SUNK)];

  side.extend((0..=bands).map(|band| {
    let share = real(band) / real(bands);
    let bulge = (share * std::f64::consts::FRAC_PI_2).sin();

    (
      waist + (SHOULDER_RADIUS - waist) * bulge,
      STADDLE_HEIGHT + (eave - STADDLE_HEIGHT) * share,
    )
  }));

  let body = lathe(&side, sides);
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
  parts.solid(
    pole,
    Paint::new(POLE, Surface::Wood).along(Vec3::Y),
    Shading::Soft,
    false,
  );

  if detail.lod == Lod::Near {
    let straw = Paint::new(HAY, Surface::Thatch);

    parts.sheet(
      fringe(&mut dice, detail.count(FRINGE), lip, eave - COURSE_DROP),
      straw,
      false,
    );
    parts.sheet(
      straw_ends(&mut dice, detail.count(STRAW_ENDS), &side),
      straw.toned(STRAW_END_TONE),
      false,
    );
  }

  if detail.shows(ROPE_RADIUS * 2.0) {
    // Two ropes of twisted straw round the cap hold the thatch down in a gale.
    for share in ROPES_AT {
      let radius = lip + (BINDING_RADIUS - lip) * share + ROPE_RADIUS;
      let level = eave + (cap_top - eave) * share;

      parts.solid(
        torus(
          radius,
          ROPE_RADIUS,
          detail.sides(SIDES),
          detail.sides(ROPE_SIDES),
        )
        .moved(Vec3::Y * level),
        Paint::new(THATCH, Surface::Thatch).toned(ROPE_TONE),
        Shading::Soft,
        false,
      );
    }
  }

  if detail.shows(LOG_RADIUS * 2.0) {
    // The staddle: logs laid like spokes, their ends showing under the hay.
    let logs = detail.sides(LOGS);

    for log in 0..logs {
      let turn = TAU * (real(log) + dice.unit() * LOG_STRAY) / real(logs);
      let out = Vec3::new(turn.cos(), 0.0, turn.sin());
      let level = Vec3::Y * (STADDLE_HEIGHT - LOG_RADIUS);

      parts.solid(
        tube(
          &[
            (out * LOG_INNER + level, LOG_RADIUS),
            (
              out * (FOOT_RADIUS + LOG_SHOWS * dice.unit()) + level,
              LOG_RADIUS,
            ),
          ],
          detail.sides(LOG_SIDES),
        ),
        Paint::new(POLE, Surface::Bark).along(out),
        Shading::Soft,
        false,
      );
    }
  } else if detail.lod != Lod::Horizon {
    // Farther off the staddle is a dark drum under the hay, its grain running out from
    // the middle as its logs do (and across it at the very middle).
    parts.flowing_solid(
      lathe(
        &[(FOOT_RADIUS, -SUNK), (FOOT_RADIUS, STADDLE_HEIGHT)],
        sides,
      ),
      Paint::new(POLE, Surface::Bark),
      Shading::Soft,
      false,
      |point| Vec3::new(point.x, 0.0, point.z).unit_or(Vec3::X),
    );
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

/// Bands the body is cut into from its foot to its shoulder up close.
const BODY_BANDS: usize = 14;

/// How far the hay is tucked in where it sits on the staddle, as a share of the foot's
/// radius: just inside the logs' ends.
const FOOT_TUCK: f64 = 0.96;

/// Height of the staddle the hay sits on, in metres: logs a hand through, laid on the
/// ground.
const STADDLE_HEIGHT: f64 = 0.14;

/// Radius of a staddle log, in metres.
const LOG_RADIUS: f64 = 0.06;

/// How many logs the staddle shows round the rick up close, and the sides of each.
const LOGS: usize = 14;

/// See [`LOGS`].
const LOG_SIDES: usize = 6;

/// How far from the pole a log's inner end lies, in metres: hidden under the hay.
const LOG_INNER: f64 = 0.5;

/// The most a log's end shows beyond the foot of the hay, in metres.
const LOG_SHOWS: f64 = 0.14;

/// How far a log strays from even spacing, as a share of the gap between logs.
const LOG_STRAY: f64 = 0.6;

/// Radius of a straw rope, in metres: as thick as a wrist.
const ROPE_RADIUS: f64 = 0.025;

/// Sides round a rope up close.
const ROPE_SIDES: usize = 5;

/// How far up the cap each rope lies, as shares of the cap's height.
const ROPES_AT: [f64; 2] = [0.3, 0.62];

/// How bright a rope is against the thatch: twisted tight, it weathers darker.
const ROPE_TONE: f64 = 0.75;

/// Stray straw ends standing out of the body up close.
const STRAW_ENDS: usize = 2_600;

/// How bright the straw ends are against the hay: a little darker, as the shaded side
/// of the stack is, so the stack is one colour with and without them.
const STRAW_END_TONE: f64 = 0.92;
