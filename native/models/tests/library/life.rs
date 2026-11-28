//! Tests of the living things: every kind at every step of detail, hung on its bones.

use models::{Camp, Cog, LifeKind, Modelled, lying_drop};

/// Where each rung begins, in metres: the seven steps of a ladder.
const RUNG_FROM: [f64; 7] = [0.0, 15.0, 30.0, 60.0, 120.0, 240.0, 480.0];

/// The most triangles any kind may have up close: a person's near rung is the largest,
/// measured at 17,640; a firm limit a little above it keeps a crowd within its budget.
const MOST_NEAR_TRIANGLES: usize = 16_000;

/// The most triangles a person may have up close. A person is the one kind drawn at arm's
/// length, where the eye reads the shape of a shoulder and the folds of a tunic, so it is
/// allowed more than the rest: the owner asked for more polygons while the hardware keeps
/// up. Measured at 17,640; the limit is set at 30,000 so that a better body still fits.
const MOST_NEAR_PERSON_TRIANGLES: usize = 30_000;

/// The most triangles any kind may have as the stand-in for the horizon.
const MOST_HORIZON_TRIANGLES: usize = 1_500;

#[test]
fn every_kind_has_seven_rungs_each_no_finer_than_the_one_before() {
  for kind in LifeKind::ALL {
    let model = kind.model(1.0, 0);
    let from: Vec<f64> = model.rungs.iter().map(|rung| rung.from_metres).collect();
    let counts = model.triangle_counts();

    println!("{:>10}: {counts:?}", kind.name());
    assert_eq!(from, RUNG_FROM, "{}: where the rungs begin", kind.name());
    assert!(
      counts.windows(2).all(|pair| pair[1] <= pair[0]),
      "{}: a farther rung has more triangles: {counts:?}",
      kind.name()
    );
    assert!(counts[0] > 0, "{}: nothing up close", kind.name());
    let most = if kind == LifeKind::Person {
      MOST_NEAR_PERSON_TRIANGLES
    } else {
      MOST_NEAR_TRIANGLES
    };

    assert!(
      counts[0] <= most,
      "{}: {} triangles up close",
      kind.name(),
      counts[0]
    );
    assert!(
      counts[6] <= MOST_HORIZON_TRIANGLES,
      "{}: {} triangles on the horizon",
      kind.name(),
      counts[6]
    );
  }
}

#[test]
fn every_corner_hangs_on_a_bone_the_kind_has_and_every_bone_after_its_parent() {
  for kind in LifeKind::ALL {
    let model = kind.model(1.0, 0);

    for (at, bone) in model.bones.iter().enumerate() {
      if let Some(parent) = bone.parent {
        assert!(
          parent < at,
          "{}: bone {at} hangs from {parent}",
          kind.name()
        );
      } else {
        assert_eq!(at, 0, "{}: only the first bone is the body", kind.name());
      }
    }

    for rung in &model.rungs {
      assert!(
        rung
          .mesh
          .vertices
          .iter()
          .all(|vertex| usize::from(vertex.bone) < model.bones.len()),
        "{}: a corner on a bone it does not have",
        kind.name()
      );
      assert!(
        rung
          .mesh
          .indices
          .iter()
          .all(|&index| usize::try_from(index).unwrap() < rung.mesh.vertices.len()),
        "{}: a triangle names a corner it does not have",
        kind.name()
      );
    }
  }
}

#[test]
fn a_person_reaches_no_further_from_a_bone_than_a_rod_held_out() {
  // A rod reaches 3 m ahead of the hand it is held in; nothing else of a person goes so
  // far from its bone. Measured: under 3.2 m.
  let reach = LifeKind::Person.model(1.0, 0).reach();

  assert!(reach > 1.0 && reach < 3.2, "a person reaches {reach} m");
}

#[test]
fn a_lying_beast_sinks_its_belly_toward_the_ground() {
  for kind in LifeKind::ALL {
    if let LifeKind::Beast(species) = kind {
      let drop = lying_drop(species);

      assert!(
        drop > 0.0 && drop < 1.6,
        "{}: lies down by {drop} m",
        kind.name()
      );
    }
  }
}

#[test]
fn the_ship_and_the_camp_are_whole_surfaces_at_every_level() {
  for (name, chain) in [("cog", Cog.lods(1.0)), ("camp", Camp.lods(1.0))] {
    for (level, model) in chain.levels.iter().enumerate() {
      assert!(model.triangle_count() > 0, "{name}: level {level} is empty");
      assert!(
        model.solid.faults().is_empty(),
        "{name}: level {level}: {:?}",
        model.solid.faults().first()
      );
    }

    println!(
      "{name}: {:?}",
      chain
        .levels
        .iter()
        .map(models::Model::triangle_count)
        .collect::<Vec<_>>()
    );
  }
}
