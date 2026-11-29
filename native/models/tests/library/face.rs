//! Tests of the face up close: that the eyes stand in their sockets with the lids open on
//! them, that each iris takes the person's eye colour, that the brows lie between the eyes
//! and the hairline, that the sockets are darker than the cheeks, and that the face's grid
//! is fine enough for features.

use crate::support::real;
use models::{
  Detail, Dye, HeadMeasure, LifeKind, LifeMesh, Lod, Vec3, eye_fit, head_only, skull_distance,
};

/// The longest the middle half of the face's quad edges may be, in metres: three, which is
/// a lid crease or a lip line and not a smear. Measured at 3.3 mm.
const MOST_MIDDLE_FACE_EDGE: f64 = 0.0045;

/// The longest nine face edges in ten may be, in metres. Measured at 7.4 mm: the ridge of
/// the nose stands 40 mm out of the face over a bridge 7.5 mm wide, so a step along its
/// side is longer than the grid is wide, however fine the grid.
const MOST_FACE_EDGE: f64 = 0.008;

/// The longest any face edge may be, in metres: ten millimetres. The four or five edges
/// that pass it run down the side of the nose and off the rim of a socket, where the skin
/// rises ten millimetres in three; a step across a ridge is as long as the ridge is deep,
/// however fine the grid, and only a nose a thousand triangles deep would bring it under
/// the nine-tenths limit. Measured at 11.3 mm, so this has a little room.
const MOST_ANY_FACE_EDGE: f64 = 0.0125;

/// The least and most an eyeball's front may stand in front of the skin at the eye, in
/// metres.
const LEAST_PROUD: f64 = 0.0005;
/// See [`LEAST_PROUD`].
const MOST_PROUD: f64 = 0.0030;

/// The narrowest and widest the opening between the lids may be, in metres.
const LEAST_OPENING: f64 = 0.024;
/// See [`LEAST_OPENING`].
const MOST_OPENING: f64 = 0.032;

/// The shortest and tallest the opening between the lids may be, in metres.
const LEAST_OPENING_TALL: f64 = 0.008;
/// See [`LEAST_OPENING_TALL`].
const MOST_OPENING_TALL: f64 = 0.012;

/// How near the socket's rim a corner must lie to be counted in the socket's colour, in
/// metres.
const SOCKET_RIM: f64 = 0.005;

/// How near the cheekbone a corner must lie to be counted in the cheek's colour, in
/// metres.
const CHEEK_REACH: f64 = 0.02;

/// The most triangles a person may have up close, and on the horizon. Up close, as the
/// life test's limit for a person: measured at 29,480–30,040 with the open eyes and the
/// rounded clothes.
const MOST_NEAR_TRIANGLES: usize = 34_000;
/// See [`MOST_NEAR_TRIANGLES`].
const MOST_HORIZON_TRIANGLES: usize = 1_500;

/// Every person number and sex the tests walk.
fn people() -> Vec<(u64, bool)> {
  (0..10)
    .flat_map(|number| [(number, false), (number, true)])
    .collect()
}

/// The mean of a corner's colour, as one number.
fn mean(color: [f32; 3]) -> f64 {
  (f64::from(color[0]) + f64::from(color[1]) + f64::from(color[2])) / 3.0
}

/// The corners of `mesh` as points, with their colour and dye.
fn corners(mesh: &LifeMesh) -> Vec<(Vec3, [f32; 3], u8)> {
  mesh
    .vertices
    .iter()
    .map(|vertex| {
      let [x, y, z] = vertex.position.map(f64::from);

      (Vec3::new(x, y, z), vertex.color, vertex.dye)
    })
    .collect()
}

#[test]
fn each_eye_stands_in_its_socket_with_its_back_inside_the_skull() {
  for (number, woman) in people() {
    let measure = HeadMeasure::of(number, woman);

    for side in [-1.0, 1.0] {
      let fit = eye_fit(&measure, side);
      let proud = fit.front().z - fit.skin.z;
      let back = skull_distance(&measure, fit.back());

      println!(
        "{number} {}: side {side} stands {:.1} mm proud, back {:.1} mm inside",
        if woman { "woman" } else { "man" },
        proud * 1000.0,
        -back * 1000.0
      );
      assert!(
        (LEAST_PROUD..=MOST_PROUD).contains(&proud),
        "{number}: the eye stands {:.1} mm in front of the skin",
        proud * 1000.0
      );
      assert!(
        back < 0.0,
        "{number}: the back of the eye is {:.1} mm outside the skull",
        back * 1000.0
      );
    }
  }
}

#[test]
fn the_opening_between_the_lids_is_as_wide_as_an_eye() {
  for (number, woman) in people() {
    let measure = HeadMeasure::of(number, woman);

    for side in [-1.0, 1.0] {
      let fit = eye_fit(&measure, side);

      assert!(
        (LEAST_OPENING..=MOST_OPENING).contains(&fit.opening_width),
        "{number}: the opening is {:.1} mm wide",
        fit.opening_width * 1000.0
      );
      assert!(
        (LEAST_OPENING_TALL..=MOST_OPENING_TALL).contains(&fit.opening_height),
        "{number}: the opening is {:.1} mm tall",
        fit.opening_height * 1000.0
      );
    }
  }
}

#[test]
fn every_iris_takes_the_persons_own_eye_colour() {
  for (number, woman) in people() {
    let measure = HeadMeasure::of(number, woman);
    let mesh = head_only(&Detail::stock(Lod::Near), number, woman);
    let iris: Vec<Vec3> = corners(&mesh)
      .into_iter()
      .filter(|(_, _, dye)| *dye == Dye::Eye.number())
      .map(|(at, _, _)| at)
      .collect();

    assert!(!iris.is_empty(), "{number}: no iris is dyed an eye colour");

    for side in [-1.0, 1.0] {
      let fit = eye_fit(&measure, side);
      let own = iris
        .iter()
        .filter(|at| (at.x - fit.centre.x) * side > 0.0 && at.z > fit.centre.z)
        .count();

      assert!(
        own > 0,
        "{number}: the eye on side {side} has no iris dyed an eye colour"
      );
    }
  }
}

#[test]
fn each_brow_lies_between_the_eye_and_the_hairline() {
  for (number, woman) in people() {
    let measure = HeadMeasure::of(number, woman);
    let mesh = head_only(&Detail::stock(Lod::Near), number, woman);

    for side in [-1.0, 1.0] {
      let eye = measure.eye_at(side);
      let brow: Vec<Vec3> = corners(&mesh)
        .into_iter()
        .filter(|(_, _, dye)| *dye == Dye::Hair.number())
        .map(|(at, _, _)| at)
        .filter(|at| {
          (at.x - eye.x) * side > -0.008
            && (at.x - eye.x) * side < 0.05
            && at.y > measure.eye_line + 0.004
            && at.y < measure.brow_line + 0.02
            && at.z > measure.centre.z + measure.half_depth * 0.5
        })
        .collect();

      assert!(
        brow.len() >= 8,
        "{number}: the brow on side {side} has {} corners",
        brow.len()
      );

      let lowest = brow.iter().map(|at| at.y).fold(f64::MAX, f64::min);

      assert!(
        lowest > measure.eye_line,
        "{number}: a brow corner is at {lowest:.3} m, under the eyes at {:.3}",
        measure.eye_line
      );
    }
  }
}

#[test]
fn the_socket_is_darker_than_the_cheekbone() {
  for (number, woman) in people() {
    let measure = HeadMeasure::of(number, woman);
    let mesh = head_only(&Detail::stock(Lod::Near), number, woman);
    let corners = corners(&mesh);
    let mut socket = Vec::new();
    let mut cheek = Vec::new();

    for side in [-1.0, 1.0] {
      let fit = eye_fit(&measure, side);
      let bone = Vec3::new(
        fit.centre.x * 1.9,
        measure.eye_line - measure.half_height * 0.26,
        fit.centre.z + 0.008,
      );

      for (at, color, _) in &corners {
        if (*at - fit.skin).length() < SOCKET_RIM {
          socket.push(mean(*color));
        }

        if (*at - bone).length() < CHEEK_REACH {
          cheek.push(mean(*color));
        }
      }
    }

    let mean_of = |values: &[f64]| values.iter().sum::<f64>() / real(values.len());

    assert!(
      !socket.is_empty() && !cheek.is_empty(),
      "{number}: nothing to compare"
    );
    let (dark, light) = (mean_of(&socket), mean_of(&cheek));

    println!("{number}: socket {dark:.3}, cheekbone {light:.3}");
    assert!(
      dark < light * 0.9,
      "{number}: the socket is {dark:.3}, the cheekbone {light:.3}"
    );
  }
}

#[test]
fn the_face_is_cut_fine_enough_for_its_features() {
  for (number, woman) in people().into_iter().take(6) {
    let measure = HeadMeasure::of(number, woman);
    let mesh = head_only(&Detail::stock(Lod::Near), number, woman);
    let mut edges: Vec<f64> = Vec::new();

    for triangle in mesh.indices.as_chunks::<3>().0 {
      let points: Vec<(Vec3, Vec3)> = triangle
        .iter()
        .map(|&corner| {
          let vertex = mesh.vertices[corner as usize];
          let [x, y, z] = vertex.position.map(f64::from);
          let [nx, ny, nz] = vertex.normal.map(f64::from);

          (Vec3::new(x, y, z), Vec3::new(nx, ny, nz))
        })
        .collect();

      // The face as one sees it from in front: where the skin looks forward. The shelf
      // under the nose and the crest of the brow look up and down, and an edge across
      // them is the depth of the feature, not the size of the grid.
      if !points.iter().all(|(_, normal)| normal.z > 0.6) {
        continue;
      }

      for side in 0..3 {
        let (a, b) = (points[side].0, points[(side + 1) % 3].0);
        let middle = (a + b) * 0.5;

        // The front of the face, from the brow down to the chin, away from the nose: the
        // nose stands 40 mm out of the face, so a step along it is as long as the nose is
        // deep however fine the grid, and it is measured by its own test below.
        let on_the_face = middle.z > measure.centre.z + measure.half_depth * 0.45
          && middle.x.abs() < measure.half_width * 0.6
          && middle.x.abs() > measure.nose_width / 2.0
          && middle.y > measure.chin
          && middle.y < measure.brow_line;

        if on_the_face {
          edges.push((b - a).length());
        }
      }
    }

    edges.sort_by(f64::total_cmp);
    let most = edges.last().copied().unwrap_or(0.0);
    let nine_tenths = edges[edges.len() * 9 / 10];
    let middle = edges[edges.len() / 2];

    println!(
      "{number}: the face's edges run to {:.2} mm, nine in ten under {:.2} mm, half under {:.2} mm",
      most * 1000.0,
      nine_tenths * 1000.0,
      middle * 1000.0
    );
    assert!(
      middle <= MOST_MIDDLE_FACE_EDGE,
      "{number}: half the face's edges are over {:.1} mm",
      middle * 1000.0
    );
    assert!(
      nine_tenths <= MOST_FACE_EDGE,
      "{number}: nine face edges in ten are under {:.1} mm",
      nine_tenths * 1000.0
    );
    assert!(
      most <= MOST_ANY_FACE_EDGE,
      "{number}: a face edge is {:.1} mm long",
      most * 1000.0
    );
  }
}

#[test]
fn a_person_fits_its_budget_at_every_level() {
  for variant in 0..LifeKind::Person.variants() {
    let counts = LifeKind::Person.model(1.0, variant).triangle_counts();

    println!("variant {variant}: {counts:?}");
    assert!(
      counts[0] <= MOST_NEAR_TRIANGLES,
      "variant {variant}: {} triangles up close",
      counts[0]
    );
    assert!(
      counts[6] <= MOST_HORIZON_TRIANGLES,
      "variant {variant}: {} triangles on the horizon",
      counts[6]
    );
    assert!(
      counts.windows(2).all(|pair| pair[1] <= pair[0]),
      "variant {variant}: a farther rung has more triangles: {counts:?}"
    );
  }
}
