//! Corners given at rest land where corners given from their bone's pivot land, and a
//! corner that follows two bones lands between them.
//!
//! The GPU cannot be run here, so the arithmetic of life.wgsl and life_shadow.wgsl is
//! written out again in [`posed`] below. **The two must stay in step**: if a shader's
//! placement changes, this helper changes with it.

use glam::{Mat4, Vec3};
use models::{LifeKind, LifeVertex, rest_offsets};
use render::{BoneTurn, LivingPose, bone_matrices, narrow, rest_matrices};
use rules::character::{FigurePose, Gait, Stance, animate};

/// How far a corner may be from where the old way puts it, in metres: a tenth of a
/// millimetre, well inside what a picture can show.
const TOLERANCE: f32 = 1e-4;

/// A figure standing still with nothing moving: every joint straight.
const AT_ATTENTION: FigurePose = FigurePose {
  body_lean: 0.0,
  body_sway: 0.0,
  body_lift: 0.0,
  legs: [[0.0; 2]; 2],
  arms: [[0.0; 3]; 2],
  cloak: 0.0,
};

/// Where a corner lands, as life.wgsl and life_shadow.wgsl place it: each of its two bones
/// takes its place at rest to where the pose puts it, and the two are mixed by the second
/// bone's share. A corner on one bone only has a share of 0, so it is the first bone's
/// place alone.
fn posed(matrices: &[Mat4], position: Vec3, bone: usize, bone_b: usize, weight: f32) -> Vec3 {
  let first = matrices.get(bone).copied().unwrap_or(Mat4::IDENTITY);
  let other = matrices.get(bone_b).copied().unwrap_or(Mat4::IDENTITY);
  let a = first.transform_point3(position);
  let b = other.transform_point3(position);

  a * (1.0 - weight) + b * weight
}

/// The poses every kind is checked in: at rest, mid-walk, and lying down, each as the
/// bones a pose turns, and a person's own figure poses on top.
fn poses() -> Vec<(&'static str, LivingPose)> {
  let walk = vec![
    BoneTurn::REST,
    BoneTurn::about_x(0.4),
    BoneTurn::about_x(-0.5),
    BoneTurn::about_x(-0.4),
    BoneTurn::about_x(0.5),
    BoneTurn::about_x(0.3),
    BoneTurn::about_x(0.6),
    BoneTurn::about_x(-0.3),
    BoneTurn::about_x(-0.6),
    BoneTurn::about_x(0.2),
    BoneTurn::about_x(0.3),
  ];
  let lying = vec![
    BoneTurn::REST,
    BoneTurn::about_x(-0.2),
    BoneTurn::about_x(2.3),
    BoneTurn::about_x(2.3),
    BoneTurn::about_x(-2.3),
    BoneTurn::about_x(-2.3),
  ];
  // A person mid-stride, and a person sat on the ground with the knees up.
  let walked = {
    let mut gait = Gait::starting(0.0);
    let mut pose = AT_ATTENTION;

    for _ in 0..120 {
      (gait, pose) = animate(&gait, 1.0 / 120.0, 30.0, Stance::Ground, 0.0);
    }

    pose
  };
  let seated = {
    let mut gait = Gait::starting(0.0);
    let mut pose = AT_ATTENTION;

    for _ in 0..600 {
      (gait, pose) = animate(&gait, 1.0 / 60.0, 0.0, Stance::SittingOnGround, 0.0);
    }

    pose
  };

  vec![
    ("rest", LivingPose::Bones(Vec::new())),
    ("mid-walk", LivingPose::Bones(walk)),
    ("lying", LivingPose::Bones(lying)),
    ("figure mid-walk", LivingPose::Figure(walked)),
    ("figure seated", LivingPose::Figure(seated)),
  ]
}

/// Every model of every kind, as (the kind, the variant, the model): a person has one for
/// each hair style, every other kind one.
fn every_model() -> Vec<(LifeKind, u8, models::LifeModel)> {
  LifeKind::ALL
    .into_iter()
    .flat_map(|kind| {
      (0..kind.variants()).map(move |variant| (kind, variant, kind.model(1.0, variant)))
    })
    .collect()
}

/// What a model is called in a test's message.
fn name_of(kind: LifeKind, variant: u8) -> String {
  if kind.variants() > 1 {
    format!("{} variant {variant}", kind.name())
  } else {
    kind.name().to_owned()
  }
}

#[test]
fn every_corner_of_every_kind_lands_where_it_always_did() {
  let mut worst = 0.0_f32;
  let mut swept = 0;

  for (kind, variant, model) in every_model() {
    let name = name_of(kind, variant);
    let rest = rest_offsets(&model.bones);

    swept += 1;

    for (pose_name, pose) in poses() {
      let old = bone_matrices(&model.bones, &pose);
      let new = rest_matrices(&model.bones, &pose);

      for rung in &model.rungs {
        for vertex in &rung.mesh.vertices {
          let bone = usize::from(vertex.bone);
          let offset = rest.get(bone).copied().unwrap_or_default();
          let from_bone = Vec3::from(vertex.position);
          let at_rest = Vec3::new(
            from_bone.x + narrow(offset.x),
            from_bone.y + narrow(offset.y),
            from_bone.z + narrow(offset.z),
          );
          let was = old
            .get(bone)
            .copied()
            .unwrap_or(Mat4::IDENTITY)
            .transform_point3(from_bone);
          let now = posed(
            &new,
            at_rest,
            bone,
            usize::from(vertex.bone_b),
            f32::from(vertex.weight_b) / 255.0,
          );
          let apart = (was - now).length();

          // A corner that follows one bone only must land exactly where it always did. A
          // corner that blends two bones lands between them by design, so it is not held to
          // the old place: the blend is what the body's joints are made smooth with.
          if vertex.weight_b == 0 {
            worst = worst.max(apart);
            assert!(
              apart < TOLERANCE,
              "{name}: {pose_name}: a corner on bone {bone} moved {apart} m"
            );
          }
        }
      }
    }
  }

  assert!(swept >= 23, "only {swept} models were checked");
  println!("the largest difference between the old way and the new is {worst} m");
}

#[test]
fn a_corner_that_follows_two_bones_lands_between_them() {
  // The -x arm: the shoulder is bone 5 and the elbow bone 6, and the elbow is bent a
  // quarter turn. A corner 10 cm down the forearm, given from the elbow's pivot.
  let kind = LifeKind::Person;
  let model = kind.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let (shoulder, elbow) = (5, 6);
  let mut pose = AT_ATTENTION;

  pose.arms[0][2] = std::f64::consts::FRAC_PI_2;

  let matrices = rest_matrices(&model.bones, &LivingPose::Figure(pose));
  let offset = rest[elbow];
  let at_rest = Vec3::new(narrow(offset.x), narrow(offset.y - 0.1), narrow(offset.z));
  let alone = |bone: usize| {
    matrices
      .get(bone)
      .copied()
      .unwrap_or(Mat4::IDENTITY)
      .transform_point3(at_rest)
  };
  let (a, b) = (alone(elbow), alone(shoulder));
  let half = posed(&matrices, at_rest, elbow, shoulder, 0.5);

  // The two bones put the corner in different places, and the blend is halfway.
  assert!(
    (a - b).length() > 0.05,
    "the bend moves nothing: {a:?} {b:?}"
  );
  assert!(
    (half - (a + b) * 0.5).length() < TOLERANCE,
    "the blend is {half:?}, not halfway between {a:?} and {b:?}"
  );
  // The elbow's own bone swings the corner back with the bent forearm; the shoulder
  // leaves it hanging straight down.
  assert!(a.z < -0.05 && b.z.abs() < TOLERANCE, "{a:?} {b:?}");
}

#[test]
fn a_corner_with_no_second_bone_is_where_one_bone_puts_it() {
  // A corner that follows one bone only says so: its second bone is its own and its share of
  // it is nothing. A corner that blends says which other bone it follows and by how much.
  // Every kind but a person follows one bone throughout; a person's body and clothes blend
  // across the joints, which is what makes the skin smooth there.
  for (kind, variant, model) in every_model() {
    let name = name_of(kind, variant);

    for rung in &model.rungs {
      for vertex in &rung.mesh.vertices {
        if vertex.weight_b == 0 {
          assert_eq!(
            vertex.bone_b, vertex.bone,
            "{name}: a corner with no share follows another bone"
          );
        } else {
          assert_ne!(
            vertex.bone_b, vertex.bone,
            "{name}: a blended corner follows its own bone twice"
          );
        }
      }
    }
  }

  // A person's body does blend, at every joint.
  let person = LifeKind::Person.model(1.0, 0);
  let blended = person.rungs[0]
    .mesh
    .vertices
    .iter()
    .filter(|vertex| vertex.weight_b > 0)
    .count();

  assert!(blended > 0, "a person's body follows one bone throughout");
}

/// A corner as a builder makes it, for the size check below.
const CORNER: LifeVertex = LifeVertex {
  position: [0.0; 3],
  normal: [0.0; 3],
  color: [0.0; 3],
  roughness: 0.0,
  bone: 0,
  bone_b: 0,
  weight_b: 0,
  dye: 0,
  piece: 0,
  glow: false,
};

#[test]
fn a_corner_is_still_small() {
  // 3 + 3 + 3 floats and one more, then two whole numbers: 44 bytes before the second
  // bone, 48 after it.
  assert_eq!(size_of_val(&CORNER), 48);
}
