//! Tests of the models a person is drawn from: one for each hair style, each carrying the
//! hair of its own style alone, and one model for every other kind.

use models::{HairStyle, LifeKind, LifePiece};

#[test]
fn each_person_model_holds_the_hair_of_its_own_style_alone() {
  for style in HairStyle::ALL {
    let model = LifeKind::Person.model(1.0, style.number());
    let Some(near) = model.rungs.first() else {
      panic!("a person with no rungs");
    };
    let mut shown: Vec<u8> = near
      .mesh
      .vertices
      .iter()
      .map(|vertex| vertex.piece)
      .filter(|piece| LifePiece::HAIR.iter().any(|hair| hair.number() == *piece))
      .collect();

    shown.sort_unstable();
    shown.dedup();

    println!("{style:?}: hair pieces {shown:?}");
    assert_eq!(
      shown,
      vec![style.piece().number()],
      "{style:?}: the model holds hair of another style"
    );

    // The skull, the face, the eyes and the ears are shown on every one.
    assert!(
      near.mesh.vertices.iter().any(|vertex| vertex.piece == 0),
      "{style:?}: nothing of the head is shown on every person"
    );
  }
}

#[test]
fn a_person_has_one_model_for_each_hair_style_and_no_other_kind_has_more_than_one() {
  assert_eq!(
    usize::from(LifeKind::Person.variants()),
    HairStyle::ALL.len(),
    "a person's models are not one for each hair style"
  );

  for kind in LifeKind::ALL {
    if kind != LifeKind::Person {
      assert_eq!(kind.variants(), 1, "{}: more than one model", kind.name());
    }
  }

  // Each style's number names that style back, and each model is its own.
  let mut seen: Vec<Vec<u8>> = Vec::new();

  for style in HairStyle::ALL {
    assert_eq!(HairStyle::of_variant(style.number()), style);
    seen.push(
      LifeKind::Person.model(1.0, style.number()).rungs[0]
        .mesh
        .vertices
        .iter()
        .map(|vertex| vertex.piece)
        .collect(),
    );
  }

  for (at, one) in seen.iter().enumerate() {
    for other in seen.iter().skip(at + 1) {
      assert_ne!(one, other, "two hair styles build the same model");
    }
  }
}

/// How many triangles of `style`'s own hair a mesh of a person has.
fn hair_triangles(mesh: &models::LifeMesh, style: HairStyle) -> usize {
  let piece = style.piece().number();

  mesh
    .indices
    .as_chunks::<3>()
    .0
    .iter()
    .filter(|corners| {
      corners
        .iter()
        .all(|&corner| mesh.vertices[usize::try_from(corner).unwrap_or(0)].piece == piece)
    })
    .count()
}

#[test]
fn each_styles_hair_keeps_the_budget_of_its_level() {
  // The most triangles a style's own hair may take at each level, in the order the rungs
  // run: near, the rung between near and middle, middle, and so on.
  const MOST: [usize; 7] = [3_000, 1_700, 700, 450, 250, 220, 40];

  for style in HairStyle::ALL {
    let model = LifeKind::Person.model(1.0, style.number());
    let counts: Vec<usize> = model
      .rungs
      .iter()
      .map(|rung| hair_triangles(&rung.mesh, style))
      .collect();

    println!("{style:?}: {counts:?}");
    assert_eq!(counts.len(), MOST.len(), "{style:?}: rungs");
    assert!(
      counts.windows(2).all(|pair| pair[1] <= pair[0]),
      "{style:?}: a farther rung has more hair: {counts:?}"
    );

    for (level, (&count, &most)) in counts.iter().zip(MOST.iter()).enumerate() {
      assert!(count > 0, "{style:?}: level {level} has no hair");
      assert!(
        count <= most,
        "{style:?}: {count} hair triangles at level {level}"
      );
    }
  }
}
