//! Tests of how a person's sleeves read as pictures: the person is drawn into a depth
//! buffer at 2 mm a pixel ([`cloth_picture`]), and the pixels of bare skin are counted, so
//! that a sleeve is measured as cloth over an arm rather than as a formula.

use super::cloth_picture::{
  ARM_OUTSIDE, ARMS, PIXEL, Part, SPAN, View, millimetres, part_of, picture, poses, real,
};
use models::{LifeKind, rest_offsets};

/// The band the arm is measured over, in metres above the soles: from the shoulder down to
/// just above the cuff at the wrist.
const ARM_BAND: (f64, f64) = (0.90, 1.50);

/// The share of the band's pixels that may still be bare skin: the wrist's own edge, where
/// the cuff ends and the hand begins.
const LEAST_COVERED: f64 = 0.99;

/// How far the sleeve's edge may stand out past the arm's own edge, in metres: 2.5 cm.
const SLEEVE_SLACK: f64 = 0.025;

/// How many pixels of the picture show bare skin on an arm, and how many pixels the band
/// holds at all. In a front or back view an arm is anything out past the trunk; in a side
/// view the trunk is clothed, so any skin in the band is an arm.
fn bare_arm_pixels(seen: &[Option<Part>], across: usize, low: f64, view: View) -> (usize, usize) {
  let mut bare = 0;
  let mut all = 0;

  for (at, part) in seen.iter().enumerate() {
    let x = -SPAN + (real(at % across) + 0.5) * PIXEL;
    let y = low + (real(at / across) + 0.5) * PIXEL;

    if y < ARM_BAND.0 || y > ARM_BAND.1 {
      continue;
    }

    let on_arm = match view {
      View::Left | View::Right => true,
      View::Front | View::Back => x.abs() > ARM_OUTSIDE,
    };

    if !on_arm {
      continue;
    }

    all += 1;

    if *part == Some(Part::Skin) {
      bare += 1;
    }
  }

  (bare, all)
}

#[test]
fn the_sleeves_cover_the_arms() {
  for variant in 0..7 {
    let model = LifeKind::Person.model(1.0, variant);

    for (pose_name, pose) in poses() {
      for view in View::ALL {
        let (seen, across, low) = picture(&model, &pose, view);
        let (bare, all) = bare_arm_pixels(&seen, across, low, view);
        let covered = 1.0 - real(bare) / real(all.max(1));

        println!(
          "variant {variant}, {pose_name}, {}: {bare} of {all} arm pixels bare ({:.2}% covered)",
          view.name(),
          covered * 100.0
        );
        assert!(
          covered >= LEAST_COVERED,
          "variant {variant}, {pose_name}, {}: {bare} of {all} arm pixels are bare skin",
          view.name()
        );
      }
    }
  }
}

#[test]
fn the_sleeve_lies_on_the_arm_and_not_out_past_it() {
  // The arm's own skin and the sleeve over it are built from one profile at one set of
  // heights: at every ring the sleeve's edge is the arm's edge plus the cloth's stand-off,
  // and no more.
  for variant in 0..7 {
    let model = LifeKind::Person.model(1.0, variant);
    let rest = rest_offsets(&model.bones);
    let mesh = &model.rungs[0].mesh;
    let mut worst = 0.0_f64;
    let mut rows = 0;
    // Every corner of the arm's skin and of the sleeve, as (how far up, how far out).
    let mut arms: Vec<(f64, f64)> = Vec::new();
    let mut sleeves: Vec<(f64, f64)> = Vec::new();

    for vertex in &mesh.vertices {
      let bone = usize::from(vertex.bone);

      if !ARMS.contains(&bone) {
        continue;
      }

      let y = f64::from(vertex.position[1]) + rest[bone].y;
      let out = (f64::from(vertex.position[0]) + rest[bone].x).abs();

      match part_of(vertex.dye) {
        Part::Skin => arms.push((y, out)),
        Part::Tunic => sleeves.push((y, out)),
        Part::Cloak | Part::Other => {}
      }
    }

    // At each height where the arm has corners and the sleeve too, the two widest.
    let mut widest: std::collections::BTreeMap<usize, (f64, f64)> =
      std::collections::BTreeMap::new();

    for &(y, out) in &arms {
      let entry = widest.entry(millimetres(y)).or_default();

      entry.0 = entry.0.max(out);
    }

    for &(y, out) in &sleeves {
      let entry = widest.entry(millimetres(y)).or_default();

      entry.1 = entry.1.max(out);
    }

    for (at, (body, cloth)) in &widest {
      if *body == 0.0 || *cloth == 0.0 {
        continue;
      }

      rows += 1;

      if cloth - body > SLEEVE_SLACK {
        println!("  at {at} mm: the arm reaches {body:.4} m, the sleeve {cloth:.4} m");
      }

      worst = worst.max(cloth - body);
    }

    assert!(rows >= 5, "variant {variant}: only {rows} rings measured");
    println!("variant {variant}: the sleeve stands {worst:.4} m out past the arm at its most");
    assert!(
      worst <= SLEEVE_SLACK,
      "variant {variant}: the sleeve stands {worst:.3} m out past the arm"
    );
  }
}
