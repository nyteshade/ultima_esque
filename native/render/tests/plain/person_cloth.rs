//! Tests of how a person's clothes read as cloth on a body: that the shoulders slope, that
//! the outline is widest at the shoulders and not past them, that the folds are round, that
//! the cloak's hem is a curve, and that its edges show the cloth's thickness.

use models::{LifeKind, LifePiece, Vec3, rest_offsets};

/// The skin dye's number: the body's own corners are the ones painted with it.
const SKIN: u8 = 1;

/// The tunic dye's number: the tunic and the gown are painted with it.
const TUNIC: u8 = 3;

/// The cloak dye's number.
const CLOAK: u8 = 5;

/// The cloak's bone: the cloak hangs on its own bone, not the body's.
const CLOAK_BONE: u8 = 9;

/// The band the shoulder is measured over, in metres above the soles: the top of the
/// deltoids, below where the neck begins.
const SHOULDER_BAND: (f64, f64) = (1.44, 1.55);

/// How far out the body's neck reaches, in metres: the half-width of the trunk at the base
/// of the neck. The shoulder's slope is measured from here, where the neck ends and the
/// trapezius begins.
const NECK_HALF: f64 = 0.075;

/// How near a corner must be to a height or a width to count as at it, in metres.
const NEAR: f64 = 0.02;

/// The steepest a shoulder may slope, and the shallowest, in degrees below horizontal. A
/// real adult's shoulder falls at about 20 degrees.
const SHOULDER_SLOPE: (f64, f64) = (15.0, 22.0);

/// How far a garment may stand out past the body's own shoulder point, in metres: 4 cm.
const PROUD: f64 = 0.04;

/// The widest angle two neighbouring faces of a garment's cloth may make, in degrees,
/// except at a hem's or an opening's own edge.
const ROUNDEST_FOLD: f64 = 45.0;

/// How much the cloak's hem must vary in height around it, in metres: 3 to 6 cm.
const CLOAK_HEM_VARIATION: (f64, f64) = (0.03, 0.06);

/// A person's corners in the figure's own space at rest, as points.
fn corners(mesh: &models::LifeMesh, rest: &[Vec3]) -> Vec<(Vec3, u8, u8, u8)> {
  mesh
    .vertices
    .iter()
    .map(|vertex| {
      let at = vertex.position.map(f64::from);
      let offset = rest
        .get(usize::from(vertex.bone))
        .copied()
        .unwrap_or_default();

      (
        Vec3::new(at[0] + offset.x, at[1] + offset.y, at[2] + offset.z),
        vertex.piece,
        vertex.dye,
        vertex.bone,
      )
    })
    .collect()
}

/// The slope, in degrees below horizontal, of the line from the top edge at the neck's own
/// half-width out to the widest corner of `mine` in the shoulder band.
fn shoulder_slope(mine: &[Vec3]) -> f64 {
  let mut neck = f64::MIN;
  let mut outer = (0.0_f64, 0.0_f64);

  for at in mine {
    if at.y < SHOULDER_BAND.0 || at.y > SHOULDER_BAND.1 {
      continue;
    }
    if at.x.abs() > outer.0 {
      outer = (at.x.abs(), at.y);
    }
    if (at.x.abs() - NECK_HALF).abs() < NEAR {
      neck = neck.max(at.y);
    }
  }

  if neck == f64::MIN || outer.0 <= NECK_HALF {
    return 0.0;
  }

  ((neck - outer.1) / (outer.0 - NECK_HALF))
    .atan()
    .to_degrees()
}

#[test]
fn the_shoulders_slope_from_the_neck_to_the_shoulder_point() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let all = corners(&model.rungs[0].mesh, &rest);

  // The body's own outline is its skin, on the trunk and on the deltoids both.
  let body: Vec<Vec3> = all
    .iter()
    .filter(|(_, _, d, _)| *d == SKIN)
    .map(|(at, _, _, _)| *at)
    .collect();
  let tunic: Vec<Vec3> = all
    .iter()
    .filter(|(_, p, d, b)| *p == 0 && *d == TUNIC && *b == 0)
    .map(|(at, _, _, _)| *at)
    .collect();
  let cloak: Vec<Vec3> = all
    .iter()
    .filter(|(_, p, d, b)| *p == LifePiece::Cloak.number() && *d == CLOAK && *b == CLOAK_BONE)
    .map(|(at, _, _, _)| *at)
    .collect();

  for (name, mine) in [("body", &body), ("tunic", &tunic), ("cloak", &cloak)] {
    let slope = shoulder_slope(mine);

    println!("{name}: the shoulder slopes {slope:.1} degrees");
    assert!(
      (SHOULDER_SLOPE.0..=SHOULDER_SLOPE.1).contains(&slope),
      "{name}: the shoulder slopes {slope:.1} degrees, not {:.0} to {:.0}",
      SHOULDER_SLOPE.0,
      SHOULDER_SLOPE.1
    );
  }
}

#[test]
fn the_outline_is_widest_at_the_shoulders_and_not_past_them() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let all = corners(&model.rungs[0].mesh, &rest);
  let body = all
    .iter()
    .filter(|(_, _, d, _)| *d == SKIN)
    .map(|(at, _, _, _)| *at)
    .collect::<Vec<Vec3>>();
  let mut shoulder = 0.0_f64;

  for at in &body {
    if at.y > SHOULDER_BAND.0 && at.y < SHOULDER_BAND.1 {
      shoulder = shoulder.max(at.x.abs());
    }
  }

  for (name, piece, dye, bone) in [
    ("tunic", 0_u8, TUNIC, 0_u8),
    ("cloak", LifePiece::Cloak.number(), CLOAK, CLOAK_BONE),
  ] {
    let mine: Vec<Vec3> = all
      .iter()
      .filter(|(_, p, d, b)| *p == piece && *d == dye && *b == bone)
      .map(|(at, _, _, _)| *at)
      .collect();
    // The widest point of the shoulder, which is where a garment must not stand off the
    // body. A cloak flares below it, as a cloak does.
    let mut widest = (0.0_f64, 0.0_f64);

    for at in &mine {
      if at.y > SHOULDER_BAND.0 && at.y < SHOULDER_BAND.1 && at.x.abs() > widest.0 {
        widest = (at.x.abs(), at.y);
      }
    }

    let proud = widest.0 - shoulder;

    println!(
      "{name}: widest {:.3} m each side at {:.3} m up, {proud:+.3} m past the body's {shoulder:.3} m",
      widest.0, widest.1
    );
    assert!(
      proud <= PROUD,
      "{name}: stands {proud:.3} m past the body's shoulder, not {PROUD:.3}"
    );
  }
}

#[test]
fn the_folds_are_round_and_not_jagged() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let near = &model.rungs[0].mesh;
  let all = corners(near, &rest);
  let at = |index: u32| all[usize::try_from(index).unwrap()].0;
  let triangles: Vec<[u32; 3]> = near
    .indices
    .as_chunks::<3>()
    .0
    .iter()
    .map(|t| [t[0], t[1], t[2]])
    .collect();
  let normal = |t: &[u32; 3]| {
    let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));

    (b - a).cross(c - a).unit_or(Vec3::Y)
  };
  let normals: Vec<Vec3> = triangles.iter().map(normal).collect();
  let mut edges: std::collections::BTreeMap<(u32, u32), Vec<usize>> =
    std::collections::BTreeMap::new();

  for (face, t) in triangles.iter().enumerate() {
    for step in 0..3 {
      let (a, b) = (t[step], t[(step + 1) % 3]);
      let key = if a < b { (a, b) } else { (b, a) };

      edges.entry(key).or_default().push(face);
    }
  }

  for (name, piece, dye) in [
    ("tunic", 0_u8, TUNIC),
    ("cloak", LifePiece::Cloak.number(), CLOAK),
  ] {
    // A face of the garment's own cloth over the trunk: not a sleeve, not the belt.
    let cloth = |face: usize| {
      triangles[face].iter().all(|&corner| {
        let (_, p, d, b) = all[usize::try_from(corner).unwrap()];

        p == piece && d == dye && b == 0
      })
    };
    let mut worst = 0.0_f64;
    let mut jagged = 0;

    for faces in edges.values() {
      if faces.len() != 2 || !cloth(faces[0]) || !cloth(faces[1]) {
        continue;
      }

      let angle = normals[faces[0]]
        .dot(normals[faces[1]])
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees();

      if angle > ROUNDEST_FOLD {
        jagged += 1;
      }

      worst = worst.max(angle);
    }

    println!(
      "{name}: the sharpest fold turns {worst:.1} degrees, {jagged} edges over {ROUNDEST_FOLD:.0}"
    );
    assert_eq!(
      jagged, 0,
      "{name}: {jagged} edges turn more than {ROUNDEST_FOLD:.0} degrees, the sharpest {worst:.1}"
    );
  }
}

#[test]
fn the_cloaks_hem_is_a_curve_and_not_a_straight_cut() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let all = corners(&model.rungs[0].mesh, &rest);
  let mut low = f64::MAX;
  let mut high = f64::MIN;

  for (at, piece, _, bone) in &all {
    if *piece != LifePiece::Cloak.number() || *bone != CLOAK_BONE {
      continue;
    }
    // The hem's own corners: the lowest tenth of the cloak.
    if at.y < 0.50 {
      low = low.min(at.y);
      high = high.max(at.y);
    }
  }

  let variation = high - low;

  println!("the cloak's hem runs {variation:.3} m up and down");
  assert!(
    (CLOAK_HEM_VARIATION.0..=CLOAK_HEM_VARIATION.1).contains(&variation),
    "the cloak's hem varies {variation:.3} m, not {:.2} to {:.2}",
    CLOAK_HEM_VARIATION.0,
    CLOAK_HEM_VARIATION.1
  );
}

#[test]
fn the_cloaks_edges_show_the_cloths_thickness() {
  // The cloak is a sheet with two faces, and its front edges and hem are the roll between
  // them. A roll of the cloth's own thickness shades from the face's light round to the
  // underside's shade; a sliver lights as one flat dark line.
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let near = &model.rungs[0].mesh;
  let all = corners(near, &rest);
  let mut rim: Vec<f64> = Vec::new();

  for (index, (at, piece, _, bone)) in all.iter().enumerate() {
    if *piece != LifePiece::Cloak.number() || *bone != CLOAK_BONE {
      continue;
    }
    // The hem's own corners, and the front edges' below the chest.
    if at.y < 0.50 || (at.z > 0.10 && at.y < 1.20) {
      rim.push(f64::from(near.vertices[index].color[0]));
    }
  }

  let Some(&brightest) = rim.iter().reduce(|a, b| if a > b { a } else { b }) else {
    panic!("no cloak rim corners");
  };
  let Some(&darkest) = rim.iter().reduce(|a, b| if a < b { a } else { b }) else {
    panic!("no cloak rim corners");
  };

  println!(
    "the cloak's rim: {} corners, shading {darkest:.2} to {brightest:.2}",
    rim.len()
  );
  // The roll turns through the cloth's thickness, so its corners light at many angles and
  // not at one: a flat sliver would give one value.
  assert!(
    brightest - darkest > 0.10,
    "the cloak's rim shades {darkest:.2} to {brightest:.2}: one flat dark sliver"
  );
  assert!(
    brightest > 0.80,
    "the cloak's rim is dark all over, brightest {brightest:.2}"
  );
}
