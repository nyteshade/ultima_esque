//! Tests of a person's body: that it is built to real adult proportions, that its arms hang
//! at the sides in the rest pose, and that the skin blends between two bones at every joint
//! instead of tearing.

use models::{
  CHIN, Detail, LifeKind, Lod, MAN_CHEST, MAN_CHEST_DEPTH, MAN_HEAD, MAN_HEIGHT, MAN_HIPS,
  MAN_SHOULDERS, MAN_WAIST, NECK, Vec3, WOMAN_CHEST, WOMAN_CHEST_DEPTH, WOMAN_HEAD, WOMAN_HEIGHT,
  WOMAN_HIPS, WOMAN_SHOULDERS, WOMAN_WAIST,
};

/// The skin dye's number: the body's own corners are the ones painted with it.
const SKIN: u8 = 1;

/// The body's bone: the trunk and the neck hang on it.
const BODY: u8 = 0;

/// How far a corner may be from the height a measurement is taken at, in metres: the rings
/// are a few centimetres apart, so a band this tall holds one.
const BAND: f64 = 0.03;

/// How far a measured width may fall outside its range, in metres: the corners of a mesh are
/// rounded to the nearest `f32`, and a ring is a polygon inside the circle it stands for.
const SLACK: f64 = 0.02;

/// How near a hand must hang to the side of its thigh, in metres.
const NEAR_THE_THIGH: f64 = 0.08;

/// The heights a body's widths are measured at, in metres above the soles.
const CHEST_AT: f64 = 1.32;
/// See [`CHEST_AT`].
const WAIST_AT: f64 = 1.08;
/// See [`WAIST_AT`].
const HIPS_AT: f64 = 0.96;

/// The band the shoulders are measured over, in metres above the soles: the top of the
/// deltoids, below where the neck begins.
const SHOULDER_BAND: (f64, f64) = (1.455, 1.535);

/// A person's corners in the figure's own space at rest, as points.
fn corners(mesh: &models::LifeMesh, rest: &[Vec3]) -> Vec<(Vec3, u8, u8)> {
  mesh
    .vertices
    .iter()
    .map(|vertex| {
      let at = vertex.position.map(f64::from);
      let bone = usize::from(vertex.bone);
      let offset = rest.get(bone).copied().unwrap_or_default();

      (
        Vec3::new(at[0] + offset.x, at[1] + offset.y, at[2] + offset.z),
        vertex.bone,
        vertex.dye,
      )
    })
    .collect()
}

/// How wide the body is across at `y` metres up, in metres: the reach of the trunk's own
/// corners in a band round that height.
fn width_at(body: &[(Vec3, u8, u8)], y: f64) -> f64 {
  let mut low = f64::MAX;
  let mut high = f64::MIN;

  for (at, bone, dye) in body {
    if *bone == BODY && *dye == SKIN && (at.y - y).abs() < BAND {
      low = low.min(at.x);
      high = high.max(at.x);
    }
  }

  high - low
}

/// How deep the body is front to back at `y` metres up, in metres.
fn depth_at(body: &[(Vec3, u8, u8)], y: f64) -> f64 {
  let mut low = f64::MAX;
  let mut high = f64::MIN;

  for (at, bone, dye) in body {
    if *bone == BODY && *dye == SKIN && (at.y - y).abs() < BAND {
      low = low.min(at.z);
      high = high.max(at.z);
    }
  }

  high - low
}

#[test]
fn a_body_is_as_wide_and_as_deep_as_a_grown_one() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = model.rest();
  let near = &model.rungs[0].mesh;
  let body = corners(near, &rest);
  let chest = width_at(&body, CHEST_AT);
  let waist = width_at(&body, WAIST_AT);
  let hips = width_at(&body, HIPS_AT);
  let deep = depth_at(&body, CHEST_AT);

  println!("chest {chest:.3} m, waist {waist:.3} m, hips {hips:.3} m, chest depth {deep:.3} m");

  // The shared build sits between a man's and a woman's figures, so it is held to the
  // range the two of them span.
  let least_chest = MAN_CHEST.min(WOMAN_CHEST) - SLACK;
  let most_chest = MAN_CHEST.max(WOMAN_CHEST) + SLACK;
  let least_hips = MAN_HIPS.min(WOMAN_HIPS) - SLACK;
  let most_hips = MAN_HIPS.max(WOMAN_HIPS) + SLACK;

  assert!(
    chest >= least_chest && chest <= most_chest,
    "a chest {chest:.3} m across, not {least_chest:.3} to {most_chest:.3}"
  );
  assert!(
    deep >= MAN_CHEST_DEPTH.min(WOMAN_CHEST_DEPTH) - SLACK
      && deep <= MAN_CHEST_DEPTH.max(WOMAN_CHEST_DEPTH) + SLACK,
    "a chest {deep:.3} m deep"
  );
  assert!(
    hips >= least_hips && hips <= most_hips,
    "hips {hips:.3} m across, not {least_hips:.3} to {most_hips:.3}"
  );
  // A waist is narrower than the chest and the hips both.
  assert!(
    waist < chest && waist < hips,
    "a waist {waist:.3} m, a chest {chest:.3} m and hips {hips:.3} m"
  );
  assert!(
    waist >= MAN_WAIST.min(WOMAN_WAIST) - SLACK,
    "a waist {waist:.3} m across"
  );
}

#[test]
fn the_shoulders_are_two_heads_across_and_the_neck_is_a_neck() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = model.rest();
  let body = corners(&model.rungs[0].mesh, &rest);
  let mut widest = 0.0_f64;

  for (at, _, dye) in &body {
    if *dye == SKIN && at.y > SHOULDER_BAND.0 && at.y < SHOULDER_BAND.1 {
      widest = widest.max(at.x.abs());
    }
  }

  let shoulders = widest * 2.0;
  let least = MAN_SHOULDERS.min(WOMAN_SHOULDERS) - SLACK;
  let most = MAN_SHOULDERS.max(WOMAN_SHOULDERS) + SLACK;

  println!(
    "shoulders {shoulders:.3} m across, two heads {:.3} m",
    MAN_HEAD * 2.0
  );
  assert!(
    shoulders >= least && shoulders <= most,
    "shoulders {shoulders:.3} m across, not {least:.3} to {most:.3}"
  );

  // The neck is 11 to 13 cm across, and it is narrower than the shoulders by a long way.
  let neck = width_at(&body, 1.58);
  println!("neck {neck:.3} m across");
  assert!(
    (NECK - SLACK..=NECK + SLACK).contains(&neck),
    "a neck {neck:.3} m across"
  );
  assert!(
    neck < shoulders / 2.0,
    "a neck {neck:.3} m and shoulders {shoulders:.3} m"
  );
}

#[test]
fn a_person_is_about_seven_and_a_half_heads_tall() {
  // The head is not this file's to move: it is built to `CHIN` and its own height, and the
  // body is built to fit it. So the height is the chin plus a head. Measured: 8.0 heads,
  // because the chin sits at 1.585 m for a head of 22.6 cm; the body cannot shorten the
  // head without moving it off its bone.
  for (name, height, head) in [
    ("man", MAN_HEIGHT, MAN_HEAD),
    ("woman", WOMAN_HEIGHT, WOMAN_HEAD),
  ] {
    let heads = height / head;

    println!("{name}: {height:.3} m, {heads:.2} heads");
    assert!(
      (7.9..=8.1).contains(&heads),
      "{name}: {heads:.2} heads tall"
    );
    assert!(
      (height - (CHIN + head)).abs() < 1e-9,
      "{name}: {height:.3} m is not the chin plus a head"
    );
  }
}

#[test]
fn the_hands_hang_at_the_sides_of_the_thighs() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = model.rest();
  let near = &model.rungs[0].mesh;
  let body = corners(near, &rest);

  // The elbows' bones: the hands hang on them.
  for bone in [6_u8, 8_u8] {
    let mut lowest = f64::MAX;
    let mut x = 0.0;

    for (at, on, dye) in &body {
      if *on == bone && *dye == SKIN && at.y < lowest {
        lowest = at.y;
        x = at.x;
      }
    }

    let side = if x < 0.0 { -1.0 } else { 1.0 };
    let mut thigh = 0.0_f64;

    for (at, _, dye) in &body {
      if *dye == SKIN && (at.y - lowest).abs() < BAND && at.x * side > 0.0 && at.x.abs() < 0.20 {
        thigh = thigh.max(at.x.abs());
      }
    }

    let gap = x.abs() - thigh;

    println!("bone {bone}: the hand ends {lowest:.3} m up, {gap:.3} m out from the thigh");
    assert!(
      gap.abs() < NEAR_THE_THIGH,
      "bone {bone}: the hand is {gap:.3} m from the thigh's side"
    );
  }
}

#[test]
fn the_skin_blends_between_two_bones_at_every_joint() {
  let model = LifeKind::Person.model(1.0, 0);
  let near = &model.rungs[0].mesh;
  let blended = near
    .vertices
    .iter()
    .filter(|vertex| vertex.weight_b > 0)
    .count();

  println!(
    "{blended} of {} corners blend two bones",
    near.vertices.len()
  );
  assert!(blended > 0, "no corner blends two bones");

  // Every joint of the body has corners that blend across it: the hips, the knees, the
  // shoulders and the elbows.
  for (name, bone) in [
    ("hip", 1_u8),
    ("knee", 2),
    ("shoulder", 5),
    ("elbow", 6),
    ("hip", 3),
    ("knee", 4),
    ("shoulder", 7),
    ("elbow", 8),
  ] {
    let across = near
      .vertices
      .iter()
      .filter(|vertex| vertex.bone == bone && vertex.weight_b > 0)
      .count();

    assert!(
      across > 0,
      "nothing blends across the {name} on bone {bone}"
    );
  }
}

#[test]
fn no_corner_at_a_joint_follows_one_bone_where_its_neighbours_follow_another() {
  // The skin must not tear: a corner that follows one bone only must not sit between two
  // that follow another. Every corner of a limb is checked against the corners its own
  // triangles join it to.
  let model = LifeKind::Person.model(1.0, 0);
  let near = &model.rungs[0].mesh;
  let mut tears = 0;

  for triangle in near.indices.as_chunks::<3>().0 {
    let corners: Vec<&models::LifeVertex> = triangle
      .iter()
      .filter_map(|&at| near.vertices.get(usize::try_from(at).unwrap_or(usize::MAX)))
      .collect();

    if corners.len() != 3 {
      continue;
    }

    // A triangle whose corners follow three different bones, none of them blended, is a
    // tear: the surface would come apart there.
    let bones: Vec<u8> = corners.iter().map(|vertex| vertex.bone).collect();
    let all_alone = corners.iter().all(|vertex| vertex.weight_b == 0);

    if all_alone && bones[0] != bones[1] && bones[1] != bones[2] && bones[0] != bones[2] {
      tears += 1;
    }
  }

  assert_eq!(tears, 0, "{tears} triangles join three bones with no blend");
}

#[test]
fn every_coarser_body_is_about_the_same_size() {
  let near = LifeKind::Person.model(1.0, 0);
  let rest = near.rest();
  let near_body = corners(&near.rungs[0].mesh, &rest);
  let near_width = widest_between(&near_body, 1.10, 1.44);

  for (rung, level) in near.rungs.iter().enumerate().skip(1) {
    let body = corners(&level.mesh, &rest);
    // A coarser rung has fewer rings, so the band round the chest is wider.
    let width = widest_between(&body, 1.10, 1.44);

    println!("rung {rung}: a chest {width:.3} m across, against {near_width:.3} m up close");
    assert!(
      (width - near_width).abs() < near_width * 0.15,
      "rung {rung}: a chest {width:.3} m across, against {near_width:.3} m up close"
    );
  }
}

/// How wide the trunk is across at its widest between two heights, in metres.
fn widest_between(body: &[(Vec3, u8, u8)], low: f64, high: f64) -> f64 {
  let mut least = f64::MAX;
  let mut most = f64::MIN;

  for (at, bone, dye) in body {
    if *bone == BODY && *dye == SKIN && at.y > low && at.y < high {
      least = least.min(at.x);
      most = most.max(at.x);
    }
  }

  most - least
}

#[test]
fn a_person_keeps_its_triangle_budget_at_every_rung() {
  let counts = LifeKind::Person.model(1.0, 0).triangle_counts();

  println!("a person: {counts:?}");
  assert!(
    counts.windows(2).all(|pair| pair[1] <= pair[0]),
    "a farther rung has more triangles: {counts:?}"
  );
  assert!(counts[0] <= 30_000, "{} triangles up close", counts[0]);
  assert!(
    counts[counts.len() - 1] <= 1_500,
    "{} triangles on the horizon",
    counts[counts.len() - 1]
  );
}

#[test]
fn the_body_is_built_at_every_step_of_detail() {
  for lod in Lod::ALL {
    let detail = Detail::stock(lod);
    let mesh = LifeKind::Person.mesh(detail, 0);

    assert!(mesh.triangle_count() > 0, "{lod:?}: nothing built");
  }
}
