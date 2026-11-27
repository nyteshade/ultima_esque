//! Tests of the landmarks that are not buildings and the things that stand in yards.

use models::{
  ColliderShape, Detail, HedgeGrowth, Lod, MILL_SAIL_LENGTH, MarkerKind, Model, Modelled, Monument,
  YardItem,
};

use crate::support::assert_sound;

/// Length of the pier, in metres. Same value as `rules::harbour_site::PIER_LENGTH`; the
/// test crate does not depend on `rules`, and the pier must match it whoever changes it.
const PIER_LENGTH: f64 = 16.0;

/// Every monument and every sample yard item, each with its name.
fn subjects() -> Vec<(String, Box<dyn Modelled>)> {
  let monuments = Monument::ALL.into_iter().map(|monument| {
    (
      monument.name().to_owned(),
      Box::new(monument) as Box<dyn Modelled>,
    )
  });
  let items = YardItem::SAMPLES
    .into_iter()
    .map(|item| (item.name().to_owned(), Box::new(item) as Box<dyn Modelled>));

  monuments.chain(items).collect()
}

/// The size of a model's bounds: width, height and depth in metres.
fn size(model: &Model) -> [f64; 3] {
  model.bounds().expect("a model with corners").size()
}

/// A model at the near level.
fn near(subject: &dyn Modelled) -> Model {
  subject.model(Detail::stock(Lod::Near))
}

/// Fails unless `value` lies from `low` to `high`.
fn assert_within(what: &str, value: f64, low: f64, high: f64) {
  assert!(
    value >= low && value <= high,
    "{what} is {value}, not {low} to {high}"
  );
}

#[test]
fn every_landmark_and_yard_item_at_every_level_is_a_sound_mesh_with_something_in_it() {
  let subjects = subjects();
  let mut built = 0;

  for (name, subject) in &subjects {
    for lod in Lod::ALL {
      let model = subject.model(Detail::stock(lod));

      assert_sound(&format!("{name} at {lod:?}"), &model);
      assert!(model.triangle_count() > 0, "{name} at {lod:?} is empty");
      built += 1;
    }
  }

  assert_eq!(
    subjects.len(),
    Monument::ALL.len() + YardItem::SAMPLES.len(),
    "landmarks and yard items checked"
  );
  assert!(subjects.len() >= 29, "only {} subjects", subjects.len());
  assert_eq!(built, subjects.len() * 4, "models built");
}

#[test]
fn triangle_counts_do_not_rise_with_distance_and_the_horizon_stand_in_is_small() {
  let mut found = Vec::new();

  for (name, subject) in subjects() {
    let counts = subject.lods(1.0).triangle_counts();

    if !counts.windows(2).all(|pair| pair[0] >= pair[1]) {
      found.push(format!("{name}: counts rise with distance: {counts:?}"));
    }

    if counts[0] <= counts[3] {
      found.push(format!(
        "{name}: the horizon level is no smaller: {counts:?}"
      ));
    }

    if counts[3] > 64 {
      found.push(format!(
        "{name}: the horizon stand-in has {} triangles",
        counts[3]
      ));
    }
  }

  assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn the_same_thing_is_built_the_same_every_time() {
  for (name, subject) in subjects() {
    assert_eq!(
      near(subject.as_ref()),
      near(subject.as_ref()),
      "{name} differs between builds"
    );
  }
}

#[test]
fn sizes_are_those_of_the_real_things() {
  let [_, menhir, _] = size(&near(&Monument::Menhir));
  let [_, scarecrow, _] = size(&near(&Monument::Scarecrow));
  let [_, signpost, _] = size(&near(&Monument::ALL[2]));
  let [beam, boat_height, boat] = size(&near(&Monument::RowingBoat));
  let [_, lamp, _] = size(&near(&YardItem::Lamp));
  let [well, ..] = size(&near(&YardItem::Well));
  let [_, statue, _] = size(&near(&YardItem::Statue));
  let [cart_width, ..] = size(&near(&YardItem::Cart));

  // Standing stones are mostly 2 to 6 m, of which a little is in the ground.
  assert_within("the menhir's height", menhir, 4.0, 5.5);
  assert_within("the scarecrow's height", scarecrow, 1.8, 2.2);
  assert_within("the signpost's height", signpost, 2.3, 2.8);
  assert_within("the boat's length", boat, 3.6, 4.4);
  assert_within("the boat's beam", beam, 1.1, 1.5);
  assert_within("the boat's depth", boat_height, 0.4, 0.9);
  assert_within("the lamp's height", lamp, 2.8, 3.8);
  assert_within("the well's width", well, 1.7, 2.9);
  assert_within("the statue's height", statue, 3.0, 3.8);
  assert_within("the cart's width", cart_width, 1.7, 2.3);
}

#[test]
fn the_mill_sails_reach_the_length_the_mill_is_planned_by() {
  let bounds = near(&Monument::MillSails)
    .bounds()
    .expect("sails with corners");

  for (axis, name) in [(0, "across"), (1, "up")] {
    assert_within(
      &format!("the sails' reach {name}"),
      bounds.max[axis],
      MILL_SAIL_LENGTH,
      MILL_SAIL_LENGTH + 0.05,
    );
    assert_within(
      &format!("the sails' reach back {name}"),
      -bounds.min[axis],
      MILL_SAIL_LENGTH,
      MILL_SAIL_LENGTH + 0.05,
    );
  }
}

#[test]
fn the_pier_runs_its_whole_length_out_over_the_water_with_its_deck_above_it() {
  let pier = near(&Monument::Pier);
  let bounds = pier.bounds().expect("a pier with corners");

  assert_within(
    "the pier's seaward end",
    bounds.max[2],
    PIER_LENGTH - 0.01,
    PIER_LENGTH + 0.2,
  );
  assert!(
    bounds.min[1] < -1.0,
    "the piles do not go down into the water"
  );
  // Only the cargo and the mooring posts are in a walker's way.
  assert!(
    pier.colliders.len() <= 5,
    "the deck is not left clear: {:?}",
    pier.colliders
  );
}

#[test]
fn things_given_a_size_are_built_to_it() {
  let fence = size(&near(&YardItem::Fence { length: 12.0 }));
  let hedge = size(&near(&YardItem::Hedge {
    width: 14.0,
    depth: 1.2,
    growth: HedgeGrowth::Clipped,
  }));
  let paving = size(&near(&YardItem::Paving {
    width: 9.0,
    depth: 12.0,
    color: [0xa8, 0x9a, 0x78],
  }));
  let plot = size(&near(&YardItem::Plot {
    width: 7.0,
    depth: 5.0,
  }));
  let washing = size(&near(&YardItem::Washing { length: 5.0 }));

  assert_within("the fence's length", fence[0], 11.99, 12.01);
  assert_within("the fence's height", fence[1], 1.0, 1.2);
  assert_within("the hedge's width", hedge[0], 13.7, 14.15);
  assert_within("the hedge's depth", hedge[2], 0.9, 1.35);
  assert_within("the paving's width", paving[0], 8.9, 9.0);
  assert_within("the paving's depth", paving[2], 11.9, 12.0);
  assert_within("the paving's height", paving[1], 0.03, 0.08);
  assert_within("the plot's width", plot[0], 6.9, 7.01);
  assert_within("the plot's depth", plot[2], 4.9, 5.01);
  assert_within("the washing line's length", washing[0], 4.99, 5.01);
}

#[test]
fn a_seat_is_as_high_as_a_shin_is_long() {
  for backed in [false, true] {
    let seat = near(&YardItem::Seat { backed });
    let [_, height, depth] = size(&seat);

    assert_within("the seat's depth", depth, 0.4, 0.5);
    assert_within(
      "the seat's height",
      height,
      if backed { 0.85 } else { 0.44 },
      if backed { 0.95 } else { 0.46 },
    );
  }
}

#[test]
fn colliders_lie_inside_the_model_they_belong_to() {
  let mut checked = 0;

  for (name, subject) in subjects() {
    let model = near(subject.as_ref());
    let bounds = model.bounds().expect("a model with corners");

    for collider in &model.colliders {
      let (half_x, half_z) = collider.half_extent();

      assert!(
        collider.x - half_x >= bounds.min[0] - 0.05
          && collider.x + half_x <= bounds.max[0] + 0.05
          && collider.z - half_z >= bounds.min[2] - 0.05
          && collider.z + half_z <= bounds.max[2] + 0.05
          && collider.base + collider.height <= bounds.max[1] + 0.05,
        "{name}: {collider:?} reaches outside {bounds:?}"
      );
      checked += 1;
    }
  }

  assert!(checked >= 60, "only {checked} colliders were checked");
}

#[test]
fn paving_ponds_and_drains_are_walked_over_and_everything_else_that_stands_is_walked_round() {
  for item in YardItem::SAMPLES {
    let solid = !near(&item).colliders.is_empty();

    assert_eq!(
      solid,
      !matches!(
        item,
        YardItem::Paving { .. }
          | YardItem::Pond { .. }
          | YardItem::Kennel { .. }
          | YardItem::TroddenEarth { .. }
      ),
      "{}",
      item.name()
    );
  }
}

#[test]
fn the_way_into_the_shrine_from_the_south_is_clear() {
  let shrine = near(&Monument::Shrine);
  // Half the avatar's shoulders and a little: the JS's AVATAR_RADIUS.
  let walker = 0.42;
  let mut z = 6.0;

  while z > 1.5 {
    assert!(
      !shrine
        .colliders
        .iter()
        .any(|collider| collider.blocks(0.0, z, walker)),
      "something stands in the way at z = {z}"
    );
    z -= 0.1;
  }

  assert_eq!(
    shrine
      .colliders
      .iter()
      .filter(|c| matches!(c.shape, ColliderShape::Round { .. }))
      .count(),
    6,
    "pillars that block"
  );
}

#[test]
fn markers_stand_where_they_are_used() {
  let lights = |model: &Model| {
    model
      .markers
      .iter()
      .filter(|marker| matches!(marker.kind, MarkerKind::Light { .. }))
      .count()
  };
  let cave = near(&Monument::CaveMouth);
  let stall = near(&YardItem::SAMPLES[2]);

  assert_eq!(
    lights(&near(&Monument::Waystone)),
    1,
    "the waystone's light"
  );
  assert_eq!(lights(&near(&YardItem::Lamp)), 1, "the lamp's light");
  assert!(
    cave
      .markers
      .iter()
      .any(|m| m.kind == MarkerKind::Entrance && m.at.z > 2.0),
    "the cave's way in is at its mouth"
  );
  // The trader stands behind the counter, on the north side, clear of it.
  assert!(stall.markers.iter().any(|m| {
    m.kind == MarkerKind::Post
      && m.at.z < 0.0
      && !stall
        .colliders
        .iter()
        .any(|c| c.blocks(m.at.x, m.at.z, 0.0))
  }));
}
