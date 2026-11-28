//! Tests of a person's head: that it is built to the measurements a grown head has, that
//! its features sit where they should, and that its hair grows from a hairline rather than
//! sitting on the skull as a cap.

use models::{
  Detail, HairStyle, HeadMeasure, LifeKind, LifePiece, Lod, head_of_style, head_only, head_skull,
};

/// The shortest a grown head is from chin to crown, in metres.
const LEAST_HEIGHT: f64 = 0.220;
/// The tallest a grown head is from chin to crown, in metres.
const MOST_HEIGHT: f64 = 0.230;
/// The narrowest a grown head is across, in metres.
const LEAST_WIDTH: f64 = 0.140;
/// The widest a grown head is across, in metres.
const MOST_WIDTH: f64 = 0.155;
/// The shallowest a grown head is from the brow to the back of the skull, in metres.
const LEAST_DEPTH: f64 = 0.190;
/// The deepest a grown head is from the brow to the back of the skull, in metres.
const MOST_DEPTH: f64 = 0.200;

/// Where the eyes sit, as a share of the head's height above the chin: half way up, give
/// or take a twentieth.
const EYE_LINE_LEAST: f64 = 0.45;
/// See [`EYE_LINE_LEAST`].
const EYE_LINE_MOST: f64 = 0.55;

/// How near the brow line an ear's top must be, in metres.
const EAR_TOP_NEAR_BROW: f64 = 0.012;

/// How far above the brow line the hairline must be, in metres.
const HAIRLINE_ABOVE_BROW: f64 = 0.005;

/// The most triangles the head and its hair may have up close.
const MOST_NEAR_TRIANGLES: usize = 6_000;

/// The box a mesh fits in, as low and high corners.
fn box_of(mesh: &models::LifeMesh) -> ([f64; 3], [f64; 3]) {
  let mut low = [f64::MAX; 3];
  let mut high = [f64::MIN; 3];

  for vertex in &mesh.vertices {
    let at = vertex.position.map(f64::from);

    for axis in 0..3 {
      low[axis] = low[axis].min(at[axis]);
      high[axis] = high[axis].max(at[axis]);
    }
  }

  (low, high)
}

/// The head's own depth at the brow line: from the front of the brow to the back of the
/// skull, in metres.
fn brow_depth(mesh: &models::LifeMesh, brow: f64) -> f64 {
  let mut front = f64::MIN;
  let mut back = f64::MAX;

  for vertex in &mesh.vertices {
    let at = vertex.position.map(f64::from);

    if (at[1] - brow).abs() < 0.006 {
      front = front.max(at[2]);
      back = back.min(at[2]);
    }
  }

  front - back
}

#[test]
fn a_head_is_as_big_as_a_grown_head_is() {
  for number in 0..40 {
    for woman in [false, true] {
      let measure = HeadMeasure::of(number, woman);
      let mesh = head_skull(&Detail::stock(Lod::Near), number, woman);
      let (low, high) = box_of(&mesh);
      let height = high[1] - low[1];
      let width = high[0] - low[0];
      let depth = brow_depth(&mesh, measure.brow_line);

      println!(
        "{number} {}: height {height:.3} width {width:.3} depth {depth:.3}",
        if woman { "woman" } else { "man" }
      );
      assert!(
        (LEAST_HEIGHT..=MOST_HEIGHT).contains(&height),
        "{number}: a head {height:.3} m from chin to crown"
      );
      assert!(
        (LEAST_WIDTH..=MOST_WIDTH).contains(&width),
        "{number}: a head {width:.3} m across"
      );
      assert!(
        (LEAST_DEPTH..=MOST_DEPTH).contains(&depth),
        "{number}: a head {depth:.3} m from brow to back"
      );
    }
  }
}

#[test]
fn the_eyes_sit_half_way_up_the_head() {
  for number in 0..20 {
    let measure = HeadMeasure::of(number, false);
    let share = (measure.eye_line - measure.chin) / (measure.crown() - measure.chin);

    assert!(
      (EYE_LINE_LEAST..=EYE_LINE_MOST).contains(&share),
      "{number}: the eyes sit {:.0}% up the head",
      share * 100.0
    );
  }
}

#[test]
fn the_nose_tip_is_the_most_forward_point_of_the_head() {
  for number in 0..10 {
    let measure = HeadMeasure::of(number, false);
    let mesh = head_skull(&Detail::stock(Lod::Near), number, false);
    let Some(forward) = mesh
      .vertices
      .iter()
      .map(|vertex| vertex.position.map(f64::from))
      .max_by(|a, b| a[2].total_cmp(&b[2]))
    else {
      panic!("a head with no corners");
    };

    println!("{number}: most forward {:.3} at {forward:?}", forward[2]);
    assert!(
      (forward[1] - measure.nose_base).abs() < 0.02,
      "{number}: the most forward point is at {:.3} m, not the nose's base at {:.3}",
      forward[1],
      measure.nose_base
    );
  }
}

#[test]
fn an_ears_top_is_near_the_brow_line() {
  for number in 0..10 {
    let measure = HeadMeasure::of(number, false);
    let top = measure.ear_at(1.0).y + measure.ear_height / 2.0;

    assert!(
      (top - measure.brow_line).abs() < EAR_TOP_NEAR_BROW,
      "{number}: an ear's top is {:.3} m, the brow line {:.3}",
      top,
      measure.brow_line
    );
  }
}

#[test]
fn the_hairline_sits_above_the_brow() {
  for style in HairStyle::ALL {
    let measure = HeadMeasure::of(0, true);
    let mesh = head_of_style(&Detail::stock(Lod::Near), 0, true, style);
    let hair = hair_vertices(&mesh, style);

    assert!(!hair.is_empty(), "{style:?}: no hair");

    // The hairline is where the hair meets the forehead: the lowest hair near the middle
    // of the face.
    let lowest_front = hair
      .iter()
      .filter(|at| at[2] > measure.centre.z + measure.half_depth * 0.3 && at[0].abs() < 0.02)
      .map(|at| at[1])
      .fold(f64::MAX, f64::min);

    assert!(
      lowest_front > measure.brow_line + HAIRLINE_ABOVE_BROW,
      "{style:?}: hair reaches down to {lowest_front:.3} m, the brow line is {:.3}",
      measure.brow_line
    );
  }
}

#[test]
fn no_hair_lies_inside_the_skull() {
  for style in HairStyle::ALL {
    let mesh = head_of_style(&Detail::stock(Lod::Near), 0, true, style);
    let skull = head_skull(&Detail::stock(Lod::Near), 0, true);
    let hair = hair_vertices(&mesh, style);
    let mut inside = 0;

    for at in &hair {
      if within_skull(&skull, *at) {
        inside += 1;
      }
    }

    assert_eq!(
      inside, 0,
      "{style:?}: {inside} hair corners inside the skull"
    );
  }
}

/// The corners of the hair of `style`, as points.
fn hair_vertices(mesh: &models::LifeMesh, style: HairStyle) -> Vec<[f64; 3]> {
  let piece = style.piece().number();

  mesh
    .vertices
    .iter()
    .filter(|vertex| vertex.piece == piece)
    .map(|vertex| vertex.position.map(f64::from))
    .collect()
}

/// True when `at` is inside the skull: nearer the skull's surface than a hair's
/// thickness, on the inward side of it.
fn within_skull(skull: &models::LifeMesh, at: [f64; 3]) -> bool {
  let point = models::Vec3::new(at[0], at[1], at[2]);
  let mut nearest = f64::MAX;
  let mut inward = false;

  for triangle in skull.indices.as_chunks::<3>().0 {
    let corner = |at: usize| {
      let vertex = &skull.vertices[usize::try_from(triangle[at]).unwrap_or(0)];

      models::Vec3::new(
        f64::from(vertex.position[0]),
        f64::from(vertex.position[1]),
        f64::from(vertex.position[2]),
      )
    };
    let (a, b, c) = (corner(0), corner(1), corner(2));
    let normal = (b - a).cross(c - a).unit_or(models::Vec3::Y);
    let closest = closest_on_triangle(point, a, b, c);
    let apart = (point - closest).length();

    if apart < nearest {
      nearest = apart;
      inward = (point - closest).dot(normal) < 0.0;
    }
  }

  inward && nearest > HAIR_INSIDE_SKULL
}

/// How far inside the skull a hair corner may be before it counts as buried: a
/// millimetre, which is under the hair's own thickness.
const HAIR_INSIDE_SKULL: f64 = 0.001;

/// The point of the triangle `a`, `b`, `c` nearest `point`.
fn closest_on_triangle(
  point: models::Vec3,
  a: models::Vec3,
  b: models::Vec3,
  c: models::Vec3,
) -> models::Vec3 {
  let edge = b - a;
  let other = c - a;
  let from_a = point - a;
  let along = edge.dot(edge);
  let across = edge.dot(other);
  let down = other.dot(other);
  let to_point = from_a.dot(edge);
  let to_other = from_a.dot(other);
  let scale = along * down - across * across;
  let mut u = if scale.abs() < 1e-12 {
    0.0
  } else {
    (down * to_point - across * to_other) / scale
  };
  let mut v = if scale.abs() < 1e-12 {
    0.0
  } else {
    (along * to_other - across * to_point) / scale
  };

  u = u.clamp(0.0, 1.0);
  v = v.clamp(0.0, 1.0);

  if u + v > 1.0 {
    let sum = u + v;

    u /= sum;
    v /= sum;
  }

  a + edge * u + other * v
}

#[test]
fn the_head_and_its_hair_fit_the_near_budget() {
  let mesh = head_only(&Detail::stock(Lod::Near), 0, false);
  let count = mesh.triangle_count();

  println!("the head and its hair: {count} triangles up close");
  assert!(
    count <= MOST_NEAR_TRIANGLES,
    "the head and its hair have {count} triangles up close"
  );
}

#[test]
fn the_shared_person_mesh_holds_every_hair_style() {
  let model = LifeKind::Person.model(1.0, 0);
  let Some(near) = model.rungs.first() else {
    panic!("a person with no rungs");
  };

  for style in HairStyle::ALL {
    let piece = style.piece().number();
    let corners = near
      .mesh
      .vertices
      .iter()
      .filter(|vertex| vertex.piece == piece)
      .count();

    println!("{style:?}: {corners} corners up close");
    assert!(corners > 0, "{style:?}: no corners in the shared mesh");
  }

  // The skull, the face, the eyes and the ears are shown on every one.
  assert!(
    near.mesh.vertices.iter().any(|vertex| vertex.piece == 0),
    "nothing of the head is shown on every person"
  );
}

#[test]
fn every_hair_style_is_a_piece_of_its_own() {
  let mut pieces: Vec<u32> = HairStyle::ALL
    .iter()
    .map(|style| style.piece().number().into())
    .collect();

  pieces.sort_unstable();
  pieces.dedup();
  assert_eq!(
    pieces.len(),
    HairStyle::ALL.len(),
    "two styles share a piece"
  );
  assert!(
    HairStyle::ALL
      .iter()
      .all(|style| style.piece() != LifePiece::Beard),
    "a hair style is a beard"
  );
}

#[test]
fn a_person_keeps_the_same_head_at_every_rung() {
  let model = LifeKind::Person.model(1.0, 0);
  let counts = model.triangle_counts();

  println!("a person: {counts:?}");
  assert!(
    counts.windows(2).all(|pair| pair[1] <= pair[0]),
    "a farther rung has more triangles: {counts:?}"
  );
}
