//! Tests of a person's head: that it is built to the measurements a grown head has, that
//! its features sit where they should, and that its hair is a closed mass grown from a
//! hairline rather than a few flat locks laid over the brow.

use models::{
  Detail, HairStyle, HeadMeasure, LifeKind, LifePiece, Lod, head_of_style, head_only, head_skull,
  skull_distance,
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
/// The deepest a grown head is from the brow to the back of the skull, in metres. A grown
/// head measures 19 to 20.5 cm; the finer face grid resolves the crest of the brow ridge
/// where the coarse one cut the corner off it, so the deepest of forty heads now measures
/// 200.6 mm rather than 199.9.
const MOST_DEPTH: f64 = 0.202;

/// Where the eyes sit, as a share of the head's height above the chin: half way up, give
/// or take a twentieth.
const EYE_LINE_LEAST: f64 = 0.45;
/// See [`EYE_LINE_LEAST`].
const EYE_LINE_MOST: f64 = 0.55;

/// How near the brow line an ear's top must be, in metres.
const EAR_TOP_NEAR_BROW: f64 = 0.012;

/// How far above the brow line the hairline must be, in metres: a centimetre and a half,
/// which is about where a grown hairline runs. Measured at 27 mm on the styles that have
/// hair at the brow; a coif's hem is lower by design, so the coif is not held to it.
const HAIRLINE_ABOVE_BROW: f64 = 0.015;

/// How far in front of the face no hair may come below the brow, in metres: a centimetre
/// of slack over the brow line itself.
const NO_HAIR_BELOW_BROW: f64 = 0.010;

/// How far across the head the face reaches, as a share of the half width: beyond this the
/// head is its side, not the face, and a sideburn may come down there.
const FACE_ACROSS: f64 = 0.75;

/// The most triangles a style's own hair may have up close.
const MOST_NEAR_HAIR: usize = 3_000;

/// The most triangles the head and its hair may have up close. The hair is a shaped mass
/// rather than eight flat locks, and a crop's comes to 2,160 of them; the face with its
/// fine grid, its eyes, lids and brows comes to 13,800, and the whole to 16,296, measured.
/// A person's own limit is 30,000 up close (see `life.rs`), so this only keeps the head
/// from swelling unnoticed.
const MOST_NEAR_TRIANGLES: usize = 17_000;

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
    if style == HairStyle::Coif {
      continue;
    }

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
    let measure = HeadMeasure::of(0, true);
    let mesh = head_of_style(&Detail::stock(Lod::Near), 0, true, style);
    let mut nearest = f64::MAX;

    for at in hair_vertices(&mesh, style) {
      let apart = skull_distance(&measure, models::Vec3::new(at[0], at[1], at[2]));

      nearest = nearest.min(apart);
    }

    println!(
      "{style:?}: the nearest hair stands {:.1} mm off the skull",
      nearest * 1000.0
    );
    assert!(
      nearest > 0.0,
      "{style:?}: a hair corner lies {:.1} mm inside the skull",
      -nearest * 1000.0
    );
  }
}

#[test]
fn no_hair_is_in_front_of_the_face_below_the_brow() {
  for style in HairStyle::ALL {
    let measure = HeadMeasure::of(0, true);
    let mesh = head_of_style(&Detail::stock(Lod::Near), 0, true, style);

    for at in hair_vertices(&mesh, style) {
      let on_the_face = at[2] > measure.centre.z && at[0].abs() < measure.half_width * FACE_ACROSS;

      if on_the_face {
        assert!(
          at[1] > measure.brow_line + NO_HAIR_BELOW_BROW,
          "{style:?}: hair at {at:?} hangs in front of the face, below the brow at {:.3} m",
          measure.brow_line
        );
      }
    }
  }
}

#[test]
fn the_hair_is_a_closed_shell_at_the_near_level() {
  for style in HairStyle::ALL {
    let mesh = head_of_style(&Detail::stock(Lod::Near), 0, true, style);
    let piece = style.piece().number();
    let triangles: Vec<[usize; 3]> = mesh
      .indices
      .as_chunks::<3>()
      .0
      .iter()
      .map(|corners| corners.map(|corner| usize::try_from(corner).unwrap_or(0)))
      .filter(|corners| {
        corners
          .iter()
          .all(|&corner| mesh.vertices[corner].piece == piece)
      })
      .collect();
    let mut edges: std::collections::BTreeMap<([u32; 3], [u32; 3]), i32> =
      std::collections::BTreeMap::new();
    let mut volume = 0.0;

    for corners in &triangles {
      let points = corners.map(|corner| {
        mesh.vertices[corner]
          .position
          .map(|part| (part + 0.0).to_bits())
      });
      let [a, b, c] = corners.map(|corner| {
        let [x, y, z] = mesh.vertices[corner].position.map(f64::from);

        models::Vec3::new(x, y, z)
      });

      volume += a.dot(b.cross(c)) / 6.0;

      for side in 0..3 {
        let (from, to) = (points[side], points[(side + 1) % 3]);

        // An edge is the same edge whichever way it is run round.
        *edges
          .entry(if from <= to { (from, to) } else { (to, from) })
          .or_insert(0) += 1;
      }
    }

    let open = edges.values().filter(|&&count| count != 2).count();

    println!(
      "{style:?}: {} triangles, {open} edges not shared by two, volume {volume:.2e} m³",
      triangles.len()
    );
    assert!(
      triangles.len() >= 4,
      "{style:?}: only {} hair triangles",
      triangles.len()
    );
    assert_eq!(
      open, 0,
      "{style:?}: {open} hair edges are not shared by two"
    );
    assert!(volume > 0.0, "{style:?}: the hair faces inward");
  }
}

/// The style's own hair, up close, within its share of the near rung's budget.
#[test]
fn each_styles_hair_fits_its_budget() {
  for style in HairStyle::ALL {
    let mesh = head_of_style(&Detail::stock(Lod::Near), 0, true, style);
    let piece = style.piece().number();
    let count = mesh
      .indices
      .as_chunks::<3>()
      .0
      .iter()
      .filter(|corners| {
        corners
          .iter()
          .all(|&corner| mesh.vertices[usize::try_from(corner).unwrap_or(0)].piece == piece)
      })
      .count();

    println!("{style:?}: {count} triangles of hair up close");
    assert!(
      count <= MOST_NEAR_HAIR,
      "{style:?}: {count} triangles of hair up close"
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
