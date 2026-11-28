//! Tests of how a person's clothes are shaped: that the cloak hangs from both shoulders and
//! wraps round them, that the tunic hangs in folds below the belt, and that a gown's hem is
//! wavy rather than flat.

use models::{LifeKind, LifePiece, rest_offsets};

/// The skin dye's number: the body's own corners are the ones painted with it.
const SKIN: u8 = 1;

#[test]
fn the_cloak_hangs_from_both_shoulders_and_wraps_round_them() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let near = &model.rungs[0].mesh;
  let number = LifePiece::Cloak.number();
  let mut low = f64::MAX;
  let mut high = f64::MIN;
  let mut front = f64::MIN;
  let mut back = f64::MAX;

  for vertex in &near.vertices {
    if vertex.piece != number {
      continue;
    }

    let at = vertex.position.map(f64::from);
    let bone = usize::from(vertex.bone);
    let y = at[1] + rest[bone].y;
    let z = at[2] + rest[bone].z;

    low = low.min(y);
    high = high.max(y);
    front = front.max(z);
    back = back.min(z);
  }

  println!("the cloak: {low:.3} to {high:.3} m up, {back:.3} to {front:.3} m front to back");
  // It reaches the shoulders, and it comes forward round them rather than hanging as a
  // board behind the back.
  assert!(
    high > 1.45,
    "the cloak stops at {high:.3} m, short of the shoulders"
  );
  assert!(
    low < 0.55,
    "the cloak stops at {low:.3} m, short of the calf"
  );
  assert!(
    front > 0.05,
    "the cloak reaches only {front:.3} m forward: it is a board behind the back"
  );
}

#[test]
fn the_tunic_hangs_in_folds_below_the_belt() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let near = &model.rungs[0].mesh;
  let mut radii: Vec<f64> = Vec::new();

  for vertex in &near.vertices {
    if vertex.piece != 0 || vertex.dye == SKIN {
      continue;
    }

    let at = vertex.position.map(f64::from);
    let bone = usize::from(vertex.bone);
    let y = at[1] + rest[bone].y;

    if (y - 0.80).abs() < 0.01 {
      radii.push((at[0] + rest[bone].x).hypot(at[2] + rest[bone].z));
    }
  }

  let Some(&least) = radii.iter().reduce(|a, b| if a < b { a } else { b }) else {
    panic!("no tunic corners below the belt");
  };
  let Some(&most) = radii.iter().reduce(|a, b| if a > b { a } else { b }) else {
    panic!("no tunic corners below the belt");
  };

  println!("the tunic below the belt: {least:.3} to {most:.3} m out");
  assert!(
    most - least > 0.008,
    "the tunic is a smooth tube below the belt: {least:.3} to {most:.3} m out"
  );
}

#[test]
fn the_gowns_hem_is_wavy_and_not_flat() {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let near = &model.rungs[0].mesh;
  let number = LifePiece::Skirt.number();
  let mut low = f64::MAX;
  let mut high = f64::MIN;

  for vertex in &near.vertices {
    if vertex.piece != number {
      continue;
    }

    let at = vertex.position.map(f64::from);
    let bone = usize::from(vertex.bone);
    let y = at[1] + rest[bone].y;

    if y < 0.20 {
      low = low.min(y);
      high = high.max(y);
    }
  }

  println!("the gown's hem runs from {low:.3} to {high:.3} m up");
  assert!(
    high - low > 0.02,
    "the gown's hem is flat: {low:.3} to {high:.3} m up"
  );
}

#[test]
fn every_piece_a_person_may_wear_is_still_built() {
  // A person's model carries one hair style, so the pieces of all six are gathered from
  // the six models together.
  let mut pieces: Vec<u8> = (0..LifeKind::Person.variants())
    .flat_map(|variant| {
      let model = LifeKind::Person.model(1.0, variant);

      model.rungs[0]
        .mesh
        .vertices
        .iter()
        .map(|vertex| vertex.piece)
        .collect::<Vec<u8>>()
    })
    .collect();

  pieces.sort_unstable();
  pieces.dedup();

  for piece in LifePiece::ALL {
    if piece == LifePiece::Pack {
      // A pack is a beast's load, not a person's.
      continue;
    }

    assert!(
      pieces.contains(&piece.number()),
      "{piece:?} is not in any of the person's models"
    );
  }
}

#[test]
fn a_coarser_person_still_wears_every_piece() {
  let model = LifeKind::Person.model(1.0, 0);

  for (rung, level) in model.rungs.iter().enumerate() {
    let mut pieces: Vec<u8> = level
      .mesh
      .vertices
      .iter()
      .map(|vertex| vertex.piece)
      .collect();

    pieces.sort_unstable();
    pieces.dedup();

    println!("rung {rung}: pieces {pieces:?}");
    // The clothes and the hair are worn at every distance a person is drawn at; only the
    // small carried things are left out where they would be under a pixel.
    for piece in [
      LifePiece::Skirt,
      LifePiece::Cloak,
      LifePiece::Hood,
      LifePiece::StrawHat,
      LifePiece::Cap,
      LifePiece::Apron,
      LifePiece::Helm,
      LifePiece::Beard,
    ] {
      assert!(
        pieces.contains(&piece.number()),
        "rung {rung}: {piece:?} is missing"
      );
    }
  }
}

#[test]
fn a_walking_person_keeps_its_skin_whole() {
  // The skin must not tear: no triangle may join three bones with no blend between them, in
  // any pose. A tear would show as a hole in the surface.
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

    let bones: Vec<u8> = corners.iter().map(|vertex| vertex.bone).collect();
    let all_alone = corners.iter().all(|vertex| vertex.weight_b == 0);

    if all_alone && bones[0] != bones[1] && bones[1] != bones[2] && bones[0] != bones[2] {
      tears += 1;
    }
  }

  assert_eq!(tears, 0, "{tears} triangles join three bones with no blend");
}
