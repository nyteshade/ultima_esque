//! A stretch of paving: stone flags laid in courses with open joints, on a slight
//! camber.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::{real, whole};
use crate::shape::prism;

use crate::landmark::kit::{Chance, Kit, hewn_cells, mixed};

/// Width of a course of flags and the length of a flag, about, in metres. Random
/// coursed York stone: courses of 18 in to 2 ft, flags half as long again as wide.
/// (The browser version's `renderer/interiors/yard/paving.js` laid 0.8 m squares.)
const FLAG: (f64, f64) = (0.55, 0.8);

/// How far a course's width and a flag's length differ from the usual, as a share.
const UNEVEN: f64 = 0.25;

/// The most flags one stretch is laid from up close. A town's high street is over a
/// thousand flags; past this they are cut larger instead, to hold the cost.
const MOST_FLAGS: f64 = 700.0;

/// Width of the joint between flags, in metres: a finger, swept full of grit.
const JOINT: f64 = 0.018;

/// Height of the paving's top above the ground at its edges and along its crown, in
/// metres. The edge is the same value as the top in paving.js, a lip a foot does not
/// catch on; the crown is cambered a thumb higher to shed rain to the sides.
const TOP: (f64, f64) = (0.05, 0.075);

/// How far a flag's face is worn hollow or stands proud, at most, in metres.
const WEAR: f64 = 0.004;

/// The size the face of a flag is cut to up close, in metres.
const FACE: f64 = 0.3;

/// Thickness of the bed that shows in the joints, in metres, below the flags' tops.
const BED_DOWN: f64 = 0.02;

/// Colour of the bed. Same value as in paving.js.
const BED_COLOR: [u8; 3] = [0x6f, 0x69, 0x5c];

/// How far one flag differs in brightness from the next, as a share. paving.js ran
/// from 0.86 to 1.1 of the colour; flags of one quarry, worn and weathered unevenly,
/// differ more than that in sunlight, so wider here.
const TONE: f64 = 0.16;

/// How far one flag is warmer or cooler than the next, as a share of its red and its
/// blue: sandstone runs from buff to gray within one street.
const WARMTH: f64 = 0.06;

/// How many pieces the camber is drawn in across the paving, from across a street.
const CAMBER_CUTS: usize = 6;

/// The fewest pieces the camber is drawn in, even on the horizon: two, a crown, so that
/// the stand-in's top still falls away to both sides and catches the light from the
/// side as the cambered flags do. A flat top seen edge on is lit as a wall.
const FEWEST_CAMBER_CUTS: usize = 2;

/// Seed of the flags. Any fixed number serves.
const SEED: u32 = 4_409;

/// Builds paving `width` by `depth` metres in stones of colour `color`. The courses
/// run across the shorter way and the crown runs along the longer.
pub(super) fn build(width: f64, depth: f64, color: [u8; 3], detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(color, Surface::Stone);
  let bed_paint = Paint::new(BED_COLOR, Surface::Stone);
  // Worked in a space where the paving is `long` along the first axis and `short`
  // across; `place` puts a point of that space on the ground.
  let along_x = width >= depth;
  let (long, short) = if along_x {
    (width, depth)
  } else {
    (depth, width)
  };
  let place = move |a: f64, up: f64, b: f64| {
    if along_x {
      Vec3::new(a, up, b)
    } else {
      Vec3::new(b, up, a)
    }
  };
  let top_at = |across: f64| {
    let share = (2.0 * across / short).clamp(-1.0, 1.0);

    TOP.0 + (TOP.1 - TOP.0) * (1.0 - share * share)
  };

  // The bed, which shows in the joints and under the flags along the edges.
  let bed = [
    (-short / 2.0, 0.0),
    (short / 2.0, 0.0),
    (short / 2.0, TOP.0 - BED_DOWN),
    (0.0, TOP.1 - BED_DOWN),
    (-short / 2.0, TOP.0 - BED_DOWN),
  ];

  if !kit.is_horizon() {
    kit.add(
      &prism(
        &bed,
        place(-long / 2.0, 0.0, 0.0),
        place(long / 2.0, 0.0, 0.0),
        Vec3::Y,
      ),
      &bed_paint,
      Shading::Flat,
    );
  }

  if !kit.is_near() {
    // The flags as one slab on the bed, cambered across; on the horizon, bed and all.
    let foot = if kit.is_horizon() {
      0.0
    } else {
      TOP.0 - BED_DOWN
    };
    // An even number of pieces, so that the crown itself is a corner of the section
    // and the slab stands as high at every level.
    let cuts = kit
      .bands(CAMBER_CUTS)
      .max(FEWEST_CAMBER_CUTS)
      .next_multiple_of(2);
    let mut section = vec![(-short / 2.0, foot), (short / 2.0, foot)];

    for cut in 0..=cuts {
      let across = short * (0.5 - real(cut) / real(cuts));

      section.push((across, top_at(across)));
    }

    // The outline's side axis must be the short way: carried along the long axis.
    let (from, to) = (place(-long / 2.0, 0.0, 0.0), place(long / 2.0, 0.0, 0.0));

    // The slab is painted the mean of the flags and of the bed showing in their
    // joints: a joint along each side and each end of every flag.
    let joints = JOINT / FLAG.0 + JOINT / FLAG.1;

    kit.add(
      &prism(&section, from, to, Vec3::Y),
      &mixed(&stone, &bed_paint, joints),
      Shading::Soft,
    );

    return kit.finish();
  }

  // Flags are cut larger where a stretch would need too many.
  let larger = (long * short / (FLAG.0 * FLAG.1) / MOST_FLAGS)
    .sqrt()
    .max(1.0)
    * kit.coarser().sqrt();
  let courses = whole(short / (FLAG.0 * larger)).max(1);
  let grain = kit.grain(FACE) * larger;
  let mut chance = Chance::new(
    SEED,
    whole(long * 7.0 + short * 13.0).try_into().unwrap_or(0),
  );
  let mut edges: Vec<f64> = (0..=courses)
    .map(|course| short * (real(course) / real(courses) - 0.5))
    .collect();

  for edge in edges.iter_mut().skip(1).take(courses.saturating_sub(1)) {
    *edge += chance.about(UNEVEN / 2.0) * short / real(courses);
  }

  for course in edges.windows(2) {
    let (near, far) = (course[0], course[1]);
    let middle = (near + far) / 2.0;
    let mut from = -long / 2.0;

    while from < long / 2.0 - JOINT {
      let mut to = from + FLAG.1 * larger * chance.between(1.0 - UNEVEN, 1.0 + UNEVEN);

      // The last flag of a course takes what is left, if that is not a sliver.
      if long / 2.0 - to < FLAG.1 * larger * 0.4 {
        to = long / 2.0;
      }

      let size = [
        to - from - JOINT,
        BED_DOWN + chance.about(WEAR),
        far - near - JOINT,
      ];
      let cells = [
        whole((size[0] / grain).ceil()),
        1,
        whole((size[2] / grain).ceil()),
      ];
      // Each flag is bedded to the camber, tipped with it and not stepped: a course
      // laid level on a cambered bed would leave a lip at every joint for a foot to
      // catch.
      let flag = hewn_cells(size, cells, WEAR, chance.seed())
        .moved(Vec3::new((from + to) / 2.0, -BED_DOWN, middle))
        .bent(|point| place(point.x, point.y + top_at(point.z), point.z));
      // Turning the long axis onto z mirrors the flag; turn it face out again.
      let flag = if along_x { flag } else { flag.inside_out() };

      let paint = stone.toned(chance.tone(TONE)).warmed(chance.about(WARMTH));

      kit.add(&flag, &paint, Shading::Soft);
      from = to;
    }
  }

  kit.finish()
}
