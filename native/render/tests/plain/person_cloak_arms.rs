//! Tests of how a person's cloak reads as a picture: the person is drawn into a depth
//! buffer at 2 mm a pixel ([`cloth_picture`]), and the pixels and the surfaces are
//! measured, so that the cloak is seen to lie over the arms and to stand clear of the
//! cloth under it.

use super::cloth_picture::{
  ARM_OUTSIDE, CLOAK_BONE, LOW, PIXEL, Part, SPAN, View, offset_of, part_of, picture_of, poses,
  real,
};
use glam::Vec3;
use models::{LifeKind, LifeModel, LifePiece, rest_offsets};

/// The least gap between the cloak and the cloth under it, in metres: 6 mm.
const CLEAR: f64 = 0.006;

#[test]
fn the_cloak_covers_the_arms_from_behind() {
  for variant in 0..7 {
    let model = LifeKind::Person.model(1.0, variant);

    for (pose_name, pose) in poses() {
      let (seen, _depth, across) = picture_of(&model, &pose, View::Back);
      let mut trunk = 0;
      let mut arms = 0;
      let mut cloak = 0;

      for (at, part) in seen.iter().enumerate() {
        let x = -SPAN + (real(at % across) + 0.5) * PIXEL;
        let y = LOW + (real(at / across) + 0.5) * PIXEL;

        if !(1.00..=1.50).contains(&y) {
          continue;
        }

        match part {
          Some(Part::Tunic) if x.abs() > ARM_OUTSIDE => arms += 1,
          Some(Part::Tunic) => trunk += 1,
          Some(Part::Cloak) => cloak += 1,
          _ => {}
        }
      }

      println!(
        "variant {variant}, {pose_name}: {trunk} tunic pixels on the trunk showing from behind, {arms} on the arms, {cloak} cloak"
      );
      assert_eq!(
        trunk, 0,
        "variant {variant}, {pose_name}: {trunk} sleeve or tunic pixels show through the cloak's back"
      );
      // At rest the cloak covers the arms too. Mid-walk the rules hold a figure's arms a
      // little out from its sides, so a cloak hung from the shoulders lets the sleeves come
      // out past it, as a real cloak with no arm holes would.
      if pose_name == "at rest" {
        assert_eq!(
          arms, 0,
          "variant {variant}: {arms} sleeve pixels show outside the cloak from behind"
        );
      }
      assert!(
        cloak > 0,
        "variant {variant}, {pose_name}: no cloak in the picture"
      );
    }
  }
}

/// How far a point is from the nearest triangle of the cloth under the cloak, in metres,
/// looking straight in toward the body's own middle.
fn inward_gap(model: &LifeModel, at: Vec3) -> Option<(f64, Part)> {
  let mesh = &model.rungs[0].mesh;
  let rest = rest_offsets(&model.bones);
  let flat = Vec3::new(-at.x, 0.0, -at.z);
  let ray = flat.try_normalize()?;
  let mut nearest = f64::MAX;
  let mut nearest_part = Part::Other;

  for triangle in mesh.indices.as_chunks::<3>().0 {
    let corners: Vec<Vec3> = triangle
      .iter()
      .map(|&corner| {
        let vertex = &mesh.vertices[usize::try_from(corner).unwrap_or(0)];

        if part_of(vertex.dye) != Part::Tunic {
          return Vec3::splat(f32::NAN);
        }

        let bone = usize::from(vertex.bone);

        Vec3::from(vertex.position) + offset_of(rest.get(bone).copied().unwrap_or_default())
      })
      .collect();

    if corners.iter().any(|corner| corner.is_nan()) {
      continue;
    }

    let first = corners[0];

    if (first.y - at.y).abs() > 0.12 {
      continue;
    }

    if let Some(hit) = ray_triangle(at, ray, corners[0], corners[1], corners[2])
      && hit < nearest
    {
      nearest = hit;
      nearest_part = part_of(mesh.vertices[usize::try_from(triangle[0]).unwrap_or(0)].dye);
    }
  }

  (nearest != f64::MAX).then_some((nearest, nearest_part))
}

/// How far along `ray` from `from` a triangle is, if the ray meets it and the meeting is
/// ahead: the two-sided intersection of a line and a triangle.
fn ray_triangle(from: Vec3, ray: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f64> {
  let edge1 = b - a;
  let edge2 = c - a;
  let across = ray.cross(edge2);
  let determinant = edge1.dot(across);

  if determinant.abs() < 1e-12 {
    return None;
  }

  let back = 1.0 / determinant;
  let s = from - a;
  let u = s.dot(across) * back;

  if !(0.0..=1.0).contains(&u) {
    return None;
  }

  let q = s.cross(edge1);
  let v = ray.dot(q) * back;

  if v < 0.0 || u + v > 1.0 {
    return None;
  }

  let along = edge2.dot(q) * back;

  (along > 0.0).then_some(f64::from(along))
}

#[test]
fn the_cloak_stands_clear_of_the_cloth_under_it() {
  for variant in 0..7 {
    let model = LifeKind::Person.model(1.0, variant);
    let rest = rest_offsets(&model.bones);
    let mesh = &model.rungs[0].mesh;
    let number = LifePiece::Cloak.number();
    let mut worst = f64::MAX;
    let mut measured = 0;

    for vertex in &mesh.vertices {
      // The cloak's own sheet, and not the collar, which is a band round the neck.
      if vertex.piece != number || usize::from(vertex.bone) != usize::from(CLOAK_BONE) {
        continue;
      }

      let bone = usize::from(vertex.bone);
      let at = Vec3::from(vertex.position) + offset_of(rest.get(bone).copied().unwrap_or_default());

      if at.x.abs() < 0.02 || at.y > 1.50 {
        continue;
      }

      let Some((gap, under)) = inward_gap(&model, at) else {
        continue;
      };

      measured += 1;
      if gap < CLEAR {
        println!(
          "  gap {gap:.4} at ({:.3}, {:.3}, {:.3}) under {under:?}",
          at.x, at.y, at.z
        );
      }
      worst = worst.min(gap);
    }

    assert!(
      measured > 100,
      "variant {variant}: only {measured} cloak corners measured"
    );
    println!("variant {variant}: the cloak stands {worst:.4} m clear of the cloth under it");
    assert!(
      worst >= CLEAR,
      "variant {variant}: the cloak comes within {worst:.4} m of the cloth under it"
    );
  }
}
