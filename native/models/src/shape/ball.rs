//! Balls and lumps: a sphere cut into near-equal triangles, and the same pushed out of
//! round into a boulder or a crown of leaves.

use std::collections::BTreeMap;

use world::rng::Mulberry32;

use crate::math::Vec3;
use crate::number::place;

use super::shape::Shape;

/// The golden ratio: the long side of the three crossed rectangles whose corners are the
/// twelve corners of an icosahedron.
const GOLDEN: f64 = std::f64::consts::GOLDEN_RATIO;

/// The twenty faces of an icosahedron whose twelve corners are the corners of three
/// crossed golden rectangles, in the order [`ball`] lists them. Counter-clockwise seen
/// from outside.
const FACES: [[u32; 3]; 20] = [
  [0, 11, 5],
  [0, 5, 1],
  [0, 1, 7],
  [0, 7, 10],
  [0, 10, 11],
  [1, 5, 9],
  [5, 11, 4],
  [11, 10, 2],
  [10, 7, 6],
  [7, 1, 8],
  [3, 9, 4],
  [3, 4, 2],
  [3, 2, 6],
  [3, 6, 8],
  [3, 8, 9],
  [4, 9, 5],
  [2, 4, 11],
  [6, 2, 10],
  [8, 6, 7],
  [9, 8, 1],
];

/// The most times a ball is cut finer: five gives 20,480 triangles, past which a lump is
/// better built another way.
const MOST_CUTS: u32 = 5;

/// A closed ball about the origin, `radius` metres, made of near-equal triangles: an
/// icosahedron with each face cut in four `cuts` times (0 gives 20 triangles, 1 gives 80,
/// 2 gives 320, 3 gives 1,280), up to [`MOST_CUTS`].
#[must_use]
pub fn ball(radius: f64, cuts: u32) -> Shape {
  let mut shape = Shape::new();
  let corners = [
    (-1.0, GOLDEN, 0.0),
    (1.0, GOLDEN, 0.0),
    (-1.0, -GOLDEN, 0.0),
    (1.0, -GOLDEN, 0.0),
    (0.0, -1.0, GOLDEN),
    (0.0, 1.0, GOLDEN),
    (0.0, -1.0, -GOLDEN),
    (0.0, 1.0, -GOLDEN),
    (GOLDEN, 0.0, -1.0),
    (GOLDEN, 0.0, 1.0),
    (-GOLDEN, 0.0, -1.0),
    (-GOLDEN, 0.0, 1.0),
  ];

  for (x, y, z) in corners {
    shape.point(Vec3::new(x, y, z).unit_or(Vec3::Y) * radius);
  }

  let mut faces = FACES.to_vec();

  for _ in 0..cuts.min(MOST_CUTS) {
    let mut middles: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    let mut middle = |shape: &mut Shape, a: u32, b: u32| {
      *middles.entry((a.min(b), a.max(b))).or_insert_with(|| {
        let between = shape.points[place(a)].lerp(shape.points[place(b)], HALFWAY);

        shape.point(between.unit_or(Vec3::Y) * radius)
      })
    };

    faces = faces
      .iter()
      .flat_map(|&[a, b, c]| {
        let (ab, bc, ca) = (
          middle(&mut shape, a, b),
          middle(&mut shape, b, c),
          middle(&mut shape, c, a),
        );

        [[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]
      })
      .collect();
  }

  for [a, b, c] in faces {
    shape.triangle(a, b, c);
  }

  shape
}

/// The share of the way along an edge at which it is cut.
const HALFWAY: f64 = 0.5;

/// How many broad swellings and hollows a lump is given. Enough that no two views of it
/// match, few enough that each still reads as a face of the stone.
const SWELLINGS: usize = 7;

/// How tightly a swelling is held to its own side of the lump: the power its direction's
/// agreement with a point's is raised to. Four keeps a swelling to about a third of the
/// lump's surface.
const SWELLING_FOCUS: i32 = 4;

/// A closed lump about the origin: a [`ball`] pushed out of round by a few broad
/// swellings and hollows, each up to `lumpiness` of the radius (0 leaves a ball, 0.3 is
/// a boulder). The same `seed` always gives the same lump.
#[must_use]
pub fn lump(radius: f64, cuts: u32, lumpiness: f64, seed: u32) -> Shape {
  let mut rng = Mulberry32::new(seed);
  let swellings: Vec<(Vec3, f64)> = (0..SWELLINGS)
    .map(|_| {
      let toward = Vec3::new(
        rng.next_f64() * 2.0 - 1.0,
        rng.next_f64() * 2.0 - 1.0,
        rng.next_f64() * 2.0 - 1.0,
      )
      .unit_or(Vec3::Y);

      (toward, rng.next_f64() * 2.0 - 1.0)
    })
    .collect();

  ball(radius, cuts).bent(|point| {
    let outward = point.unit_or(Vec3::Y);
    let push: f64 = swellings
      .iter()
      .map(|&(toward, amount)| amount * outward.dot(toward).max(0.0).powi(SWELLING_FOCUS))
      .sum();

    point * (1.0 + lumpiness * push).max(LEAST_LUMP_SHARE)
  })
}

/// A lump is never pushed in past this share of its radius, so it cannot turn inside out
/// however its swellings fall.
const LEAST_LUMP_SHARE: f64 = 0.35;
