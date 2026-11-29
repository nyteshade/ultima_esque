//! Tests that a hedge reads as a green hedge in daylight from above, at every level of
//! detail: its top as bright as a broadleaf crown's top, its sides a little darker.
//!
//! A field's hedgerows were near-black bars seen from 30 m up while the oak and ash
//! crowns beside them were mid-green. The cause was the far levels: a hedge's stand-in
//! is a few large billows where the finer level has many small ones, and it was painted
//! by the one rule that paints every far stand-in, which matches a face's colour from
//! the side it is turned to. A stand-in's few faces are turned more squarely to the sky
//! than the crowd they stand for, so the top came out at 0.70 of a crown's top.

use models::{Detail, HedgeGrowth, Lod, Model, Modelled, Prop, PropSpecies, Vec3, YardItem};

use crate::support::real;

/// The least and the most a hedge's up-facing corners may be of a broadleaf crown's
/// up-facing corners at the same level: four fifths and a fifth over. A hedge stands in
/// its own shade and its leaves are older and dustier than a tree's, so it reads a
/// little darker than the trees round it; it must never read as a dark bar.
const TOP_SHARE: (f64, f64) = (0.8, 1.2);

/// The least and the most a hedge's side corners may be of its own top's: a hedge's
/// sides are shaded by its own top, and a little darker than it. The band is wide
/// because a hedge's corners are lit by a normal leant out of the hedge and upward, as a
/// crown's leaves are, so a flank now lights nearly as its top does: a crown's own side
/// is about 0.9 of its top. A hedge must still read a little darker from the side.
const SIDE_SHARE: (f64, f64) = (0.8, 0.96);

/// The brightness of a colour, as the eye weighs its channels: linear light, 0–1.
fn brightness(color: [f64; 3]) -> f64 {
  0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]
}

/// The mean colour of the corners of the faces that point up (`up`) or sideways, linear.
/// A face is judged by its own geometric normal, not by the normal its corners are lit
/// by: a hedge's corners are lit by a normal leant out of the hedge and upward, so the
/// lighting normal no longer says which way the face itself is turned.
fn mean_facing(model: &Model, up: bool) -> Option<[f64; 3]> {
  let mut sum = [0.0; 3];
  let mut count = 0_usize;

  for mesh in [&model.solid, &model.sheets] {
    for triangle in mesh.indices.as_chunks::<3>().0 {
      let corner = |at: usize| mesh.vertices.get(usize::try_from(triangle[at]).ok()?);
      let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else {
        continue;
      };
      let point = |vertex: &models::Vertex| {
        Vec3::new(
          f64::from(vertex.position[0]),
          f64::from(vertex.position[1]),
          f64::from(vertex.position[2]),
        )
      };
      let ny = (point(b) - point(a))
        .cross(point(c) - point(a))
        .unit_or(Vec3::Y)
        .y;
      let wanted = if up { ny > 0.5 } else { ny.abs() <= 0.5 };

      if wanted {
        for vertex in [a, b, c] {
          for (channel, total) in sum.iter_mut().enumerate() {
            *total += f64::from(vertex.color[channel]);
          }

          count += 1;
        }
      }
    }
  }

  (count > 0).then(|| sum.map(|total| total / real(count)))
}

/// Every hedge the game draws: the clipped one and a field's hedgerow at each of its
/// twelve individuals and five heights.
fn hedges() -> Vec<(&'static str, YardItem)> {
  let mut all = vec![(
    "clipped",
    YardItem::Hedge {
      width: 14.0,
      depth: 1.2,
      growth: HedgeGrowth::Clipped,
    },
  )];

  for stretch in 0..HedgeGrowth::STRETCHES {
    for height in HedgeGrowth::LOWEST..=HedgeGrowth::HIGHEST {
      all.push((
        "hedgerow",
        YardItem::Hedge {
          width: 10.0,
          depth: 1.3,
          growth: HedgeGrowth::Grown { stretch, height },
        },
      ));
    }
  }

  all
}

#[test]
fn a_hedges_top_is_as_bright_as_a_broadleaf_crowns_at_every_level() {
  let oak = Prop {
    species: PropSpecies::BroadleafA,
    variant: 0,
  };
  let mut compared = 0;

  for lod in Lod::ALL {
    let detail = Detail::stock(lod);
    let crown = mean_facing(&oak.model(detail), true)
      .map(brightness)
      .expect("a crown has corners facing up");

    for (name, hedge) in hedges() {
      let model = hedge.model(detail);
      let top = mean_facing(&model, true)
        .map(brightness)
        .expect("a hedge has corners facing up");
      let share = top / crown;

      assert!(
        share >= TOP_SHARE.0 && share <= TOP_SHARE.1,
        "{name} at {lod:?}: its top is {share:.3} of a crown's, not {:.1} to {:.1}",
        TOP_SHARE.0,
        TOP_SHARE.1
      );
      compared += 1;
    }
  }

  assert_eq!(compared, Lod::ALL.len() * hedges().len(), "hedges compared");
}

#[test]
fn a_hedges_sides_are_a_little_darker_than_its_top_at_every_level() {
  let mut compared = 0;

  for lod in Lod::ALL {
    let detail = Detail::stock(lod);

    for (name, hedge) in hedges() {
      let model = hedge.model(detail);
      let top = mean_facing(&model, true)
        .map(brightness)
        .expect("a hedge has corners facing up");
      let side = mean_facing(&model, false)
        .map(brightness)
        .expect("a hedge has corners facing sideways");
      let share = side / top;

      assert!(
        share >= SIDE_SHARE.0 && share <= SIDE_SHARE.1,
        "{name} at {lod:?}: its side is {share:.3} of its top, not {:.1} to {:.1}",
        SIDE_SHARE.0,
        SIDE_SHARE.1
      );
      compared += 1;
    }
  }

  assert_eq!(compared, Lod::ALL.len() * hedges().len(), "hedges compared");
}

#[test]
fn every_up_facing_hedge_face_has_its_corners_facing_up() {
  let mut faces = 0;

  for lod in Lod::ALL {
    let detail = Detail::stock(lod);

    for (name, hedge) in hedges() {
      let model = hedge.model(detail);

      for mesh in [&model.solid, &model.sheets] {
        for triangle in mesh.indices.as_chunks::<3>().0 {
          let corner = |at: usize| mesh.vertices.get(usize::try_from(triangle[at]).ok()?);
          let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else {
            continue;
          };
          let point = |vertex: &models::Vertex| {
            Vec3::new(
              f64::from(vertex.position[0]),
              f64::from(vertex.position[1]),
              f64::from(vertex.position[2]),
            )
          };
          let face = (point(b) - point(a)).cross(point(c) - point(a));

          if face.unit_or(Vec3::Y).y <= 0.5 {
            continue;
          }

          // A hedge's corners are lit by a normal leant out of the hedge and upward, so
          // a corner of a face turned up may lean level or a little below it, and a leaf
          // card lying flat on a flank is lit by its flank's normal. What must never
          // happen is a face turned up whose corners, taken together, face down: the
          // face would then be lit as the underside of the hedge.
          let up = [a, b, c]
            .iter()
            .map(|vertex| f64::from(vertex.normal[1]))
            .sum::<f64>();

          assert!(
            up >= 0.0,
            "{name} at {lod:?}: a face turned up has its corners facing down: {up}"
          );

          faces += 1;
        }
      }
    }
  }

  assert!(faces > 0, "no up-facing hedge face was found");
}
