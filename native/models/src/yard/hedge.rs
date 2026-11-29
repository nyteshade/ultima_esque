//! A clipped hedge: a dense mass of leaves over a dark body of twigs, on bare stems.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{nearest, real, whole};

use crate::landmark::kit::{Kit, THIN_SIDES, hewn_cells};
use crate::landmark::palette::DARK_TIMBER;

/// Height of the hedge, in metres. Same value as in `renderer/interiors/yard/hedge.js`
/// (a 1.2 m body): chest high, the height a hedge is laid and trimmed to.
const HEIGHT: f64 = 1.2;

/// How far the dark body of twigs lies inside the clipped face, in metres: the depth
/// of one season's leaves.
const INSIDE: f64 = 0.035;

/// How far apart the body's surface is given a point, up close, in metres, and how
/// far each is clipped in or out of true: shears never leave a plane.
const CLIPPED: (f64, f64) = (0.3, 0.05);

/// How far above the ground the leaves begin, in metres: the foot of a hedge is bare
/// stems, grazed and shaded out.
const BARE: f64 = 0.16;

/// How far in from the top's long edges the hedge drawn as one block is rounded off,
/// in metres: the shoulder where the leaves of the top and of the side meet, turned
/// half up and half out, about the depth of the leaves and twigs the shears leave.
const SHOULDER: f64 = 0.15;

/// How much of the bare foot is left open where the hedge is drawn as one block,
/// as a share: the stems fill the rest.
const FOOT_SHOWN: f64 = 0.75;

/// How far apart the stems stand, in metres, and their radius: hawthorn planted nine
/// inches apart in a staggered double row.
const STEMS: (f64, f64) = (0.23, 0.014);

/// How many leaves cover each square metre of the hedge's faces, up close: each 7 cm
/// by 4.5 cm leaf covers 16 cm², and they overlap about half.
const LEAVES_PER_SQUARE_METRE: f64 = 330.0;

/// The most leaves any one hedge is given up close: a field's whole hedge is still
/// one model.
const MOST_LEAVES: usize = 26_000;

/// Length and width of one leaf, in metres: a sprig of hawthorn or privet seen as
/// one blade.
const LEAF: (f64, f64) = (0.07, 0.045);

/// The longest a leaf is drawn from across a field, in metres: longer, and the
/// hedge's clipped face would bristle.
const LARGEST_LEAF: f64 = 0.12;

/// How much darker the foot of the hedge is than its top, 0–1. Same value as `shade`
/// in hedge.js.
const SHADE: f64 = 0.35;

/// How much darker the body of twigs inside is than the leaves, as a factor: the body
/// is what shows between the leaves, so it is painted their colour and not a dark
/// twig's, or the hedge reads near black wherever the leaves part.
const INNER_TONE: f64 = 1.0;

/// How bright the hedge drawn as one block is, against the colour of its leaves: the
/// block stands for the leaves themselves, which are all that shows of a clipped hedge
/// seen from above, so it is painted their colour and not the dark body's.
const BLOCK_TONE: f64 = 1.0;

/// How much of the wind the outer leaves take, 0–1: a clipped hedge only shivers.
const LEAF_WIND: f64 = 0.25;

/// Colour of the new growth on the outside. Same value as the cap in hedge.js.
const NEW_GROWTH: [u8; 3] = [0x4f, 0x7d, 0x3c];

/// Seed of the leaves and the clipping. Any fixed number serves.
const SEED: u32 = 9_011;

/// Builds a hedge `width` metres along x and `depth` metres along z.
pub(super) fn build(width: f64, depth: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  // The body is what shows between the leaves, so it is painted their colour: a dark
  // twig's would read as a black hedge wherever the leaves part.
  let body = Paint::new(NEW_GROWTH, Surface::Leaf).shaded(SHADE);
  let (half_width, half_depth) = (width / 2.0, depth / 2.0);

  kit.collide(Collider::rect(0.0, 0.0, half_width, half_depth, HEIGHT));

  if !kit.is_close() {
    // The bare foot shows the land through it; the block of leaves starts above
    // most of it.
    let foot = BARE * FOOT_SHOWN;

    // The block is painted the mean of the lit leaves and the dark between them, its
    // long top edges taken off where the leaves of the top and of the sides meet and
    // face both ways, as a box's sharp edge does not.
    kit.bank(
      [width, HEIGHT - foot, depth],
      Vec3::Y * foot,
      (
        (
          SHOULDER.min(half_depth / 2.0),
          SHOULDER.min(half_depth / 2.0),
        ),
        0.0,
      ),
      &Paint::new(NEW_GROWTH, Surface::Leaf)
        .shaded(SHADE)
        .toned(BLOCK_TONE),
    );

    return kit.finish();
  }

  // The body of twigs: a block a leaf's depth inside the clipped faces, each point
  // of it clipped a little in or out, and drawn in by as much as it is clipped out, so
  // that the twigs never stand proud of the leaves that grow on them. Where they did,
  // the body hid leaves wherever a corner of its coarse cutting fell, more at one
  // level than the next.
  let inside = INSIDE.min(half_depth / 2.0).min(half_width / 2.0);
  let clipped = CLIPPED.1.min(inside);
  let under = inside + clipped;
  let size = [
    width - 2.0 * under,
    HEIGHT - BARE - under,
    depth - 2.0 * under,
  ];
  let grain = kit.grain(CLIPPED.0);
  let cells = size.map(|side| whole((side / grain).ceil()));

  kit.place(
    hewn_cells(size, cells, clipped, SEED),
    &Frame::at(Vec3::Y * BARE),
    &body.toned(INNER_TONE),
    Shading::Round,
  );

  if kit.is_near() {
    let stems = whole(width / STEMS.0).max(1);
    let wood = Paint::new(DARK_TIMBER, Surface::Bark);

    for stem in 0..stems {
      let x = width * ((real(stem) + 0.5) / real(stems) - 0.5);
      let z = if stem % 2 == 0 { -1.0 } else { 1.0 } * half_depth * 0.35;

      kit.rod(
        (Vec3::new(x, 0.0, z), STEMS.1 * 1.3),
        (Vec3::new(x, BARE + 0.1, z * 0.6), STEMS.1),
        THIN_SIDES,
        &wood,
      );
    }
  }

  // The leaves: scattered over the top, the two long faces and the ends, in
  // proportion to their areas.
  let tall = HEIGHT - BARE;
  let areas = [
    width * depth,
    width * tall,
    width * tall,
    depth * tall,
    depth * tall,
  ];
  let total: f64 = areas.iter().sum();
  let leaves = nearest(total * LEAVES_PER_SQUARE_METRE).min(MOST_LEAVES);
  let leaf = Paint::new(NEW_GROWTH, Surface::Leaf)
    .shaded(SHADE)
    .blown(Wind::Even(LEAF_WIND));

  kit.leaves_up_to(
    leaves,
    LEAF,
    LARGEST_LEAF,
    |chance| {
      let mut pick = chance.unit() * total;
      let mut face = 0;

      for (number, area) in areas.iter().enumerate() {
        face = number;

        if pick < *area {
          break;
        }

        pick -= area;
      }

      let (along, across, up) = (
        chance.about(half_width),
        chance.about(half_depth),
        BARE + chance.unit() * tall,
      );

      match face {
        0 => (Vec3::new(along, HEIGHT - INSIDE / 2.0, across), Vec3::Y),
        1 => (Vec3::new(along, up, half_depth - INSIDE / 2.0), Vec3::Z),
        2 => (Vec3::new(along, up, -half_depth + INSIDE / 2.0), -Vec3::Z),
        3 => (Vec3::new(half_width - INSIDE / 2.0, up, across), Vec3::X),
        _ => (Vec3::new(-half_width + INSIDE / 2.0, up, across), -Vec3::X),
      }
    },
    &leaf,
    SEED,
  );
  kit.finish()
}
