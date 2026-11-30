//! The mason's move: a mass laid up of separate stones.

use world::rng::Mulberry32;

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::number::{nearest, real};
use crate::shape::block;

use super::form::rounded_block;
use super::kit::Kit;

/// The joint between two stones, in metres: a half-inch bed of lime mortar, raked back.
const JOINT: f64 = 0.012;

/// How far a stone's arrises are worn round, in metres: old rubble has no sharp edge.
const WORN: f64 = 0.014;

/// How many strips a stone's worn edge is rounded in, up close at the stock quality.
const EDGE_STRIPS: usize = 2;

/// How much the colour of one stone differs from the next, as a share: stones from
/// one quarry still weather to different greys.
const TONES: f64 = 0.16;

/// How far a course's joints are moved along from those of the course below, as a
/// share of a stone's length, at the least and at the most: never one joint over
/// another.
const BOND: (f64, f64) = (0.3, 0.7);

impl Kit {
  /// Adds a mass of coursed stone: a box `size` (width, height, depth) metres with the
  /// middle of its foot at `at`, laid in courses about `stone.1` metres high of stones
  /// about `stone.0` long, each course breaking joint with the one below and every
  /// stone a little its own colour. Only the stones that show are built: the heart of
  /// the mass is left out. Where the joints are too small to be seen it is one block.
  /// `seed` settles the bond and the colours.
  pub(super) fn coursed(
    &mut self,
    paint: &Paint,
    size: [f64; 3],
    at: Vec3,
    stone: (f64, f64),
    seed: u32,
  ) {
    // Where the joints are not laid, the mass is masonry to a renderer, whose grain paints
    // its joints. Where they are, each stone has its own real joints round it and takes
    // the grain of stone in one piece: masonry's painted joints would cross it out of
    // line with its own.
    let paint = &paint.on(Surface::Masonry);

    if !self.shows(stone.1) {
      // Too far to tell one course from the next: one block, of the colour the stones
      // and the dark joints round each mix to.
      let open = (1.0 - JOINT / stone.0) * (1.0 - JOINT / stone.1);
      let mean = paint.toned(1.0 - (1.0 - MORTAR_TONE) * (1.0 - open));

      self.solid(
        block(size[0], size[1], size[2]).moved(at),
        &mean,
        Shading::Flat,
      );

      return;
    }

    // Where the joints are too fine to see, the stones are still told apart by their
    // tones: they are laid close as plain blocks, each its own colour, of the colour
    // stone and joint mix to.
    let jointed = self.shows(JOINT);
    let (joint, paint) = if jointed {
      (JOINT, paint.laid())
    } else {
      let open = (1.0 - JOINT / stone.0) * (1.0 - JOINT / stone.1);

      (0.0, paint.toned(1.0 - (1.0 - MORTAR_TONE) * (1.0 - open)))
    };
    let paint = &paint;
    let mut rng = Mulberry32::new(seed);
    let courses = nearest(size[1] / stone.1).max(1);
    let rise = size[1] / real(courses);
    let strips = self.detail.bands(EDGE_STRIPS);

    for course in 0..courses {
      let y = at.y + rise * real(course);
      // The stones of one course along the front and the back, and along each end.
      let runs = [(size[0], size[2], false), (size[2], size[0], true)];

      for (along, across, turned) in runs {
        let count = nearest(along / stone.0).max(1);
        let length = along / real(count);
        let shift = length * (BOND.0 + (BOND.1 - BOND.0) * rng.next_f64());
        // Stones run from joint to joint; the first and the last are cut to the end.
        let mut from = 0.0;
        let mut joints: Vec<f64> = (0..count)
          .map(|stone| shift + length * real(stone))
          .collect();

        joints.push(along);

        for to in joints {
          let to = to.min(along);

          if to - from < JOINT * 2.0 {
            from = to;

            continue;
          }

          let depth = (stone.0 * DEPTH_SHARE).min(across / 2.0);

          for face in [-1.0, 1.0] {
            // The ends' stones stop short of the corners, which the fronts' stones turn.
            if turned && (from < depth || to > along - depth) && to - from < depth * 2.0 {
              continue;
            }

            let (start, end) = if turned {
              (from.max(depth), to.min(along - depth))
            } else {
              (from, to)
            };

            if end - start < JOINT * 2.0 {
              continue;
            }

            let run = end - start - joint;
            let out = face * (across - depth) / 2.0;
            let centre = (start + end) / 2.0 - along / 2.0;
            let (stone_size, place) = if turned {
              (
                [depth - joint, rise - joint, run],
                Vec3::new(out, 0.0, centre),
              )
            } else {
              (
                [run, rise - joint, depth - joint],
                Vec3::new(centre, 0.0, out),
              )
            };
            let tone = 1.0 + TONES * (rng.next_f64() - 0.5);

            let shape = if jointed {
              rounded_block(stone_size, WORN, strips)
            } else {
              block(stone_size[0], stone_size[1], stone_size[2])
            };

            self.solid(
              shape.moved(Vec3::new(at.x + place.x, y + joint / 2.0, at.z + place.z)),
              &paint.toned(tone),
              Shading::Round,
            );
          }

          from = to;
        }
      }
    }

    // The mortar and the hearting behind the stones: a plain core set back by a joint.
    self.solid(
      block(
        size[0] - JOINT * 2.0,
        size[1] - JOINT,
        size[2] - JOINT * 2.0,
      )
      .moved(at),
      &paint.toned(MORTAR_TONE),
      Shading::Flat,
    );
  }
}

/// How deep a stone is bedded into the mass, as a share of its length.
const DEPTH_SHARE: f64 = 0.55;

/// How much darker the mortar in the joints is than the stone: raked joints lie in
/// their own shadow.
const MORTAR_TONE: f64 = 0.6;
