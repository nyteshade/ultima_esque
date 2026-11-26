//! What stands on the land: the props of a chunk as the renderer is handed them.

use std::collections::BTreeSet;

use game::{DetailChoice, Land, ModelBook, Options};
use models::{PROP_VARIANTS, Prop, PropSpecies};
use render::{ChunkCoord, ThingSource};

use crate::meridian::meridian;

#[test]
fn every_prop_record_of_a_chunk_becomes_one_thing_drawn_from_a_model_the_chunk_hands_over() {
  let world = meridian();
  let land = Land::new(world.clone(), 1.0);
  let mut swept = 0;

  // A column of chunks from the north edge to the south, across sea, forest and farmland.
  for cy in 0..16 {
    let chunk = ChunkCoord { cx: 6, cy };
    let things = land.chunk(chunk).unwrap();
    let records = world.chunk_props(chunk.cx, chunk.cy).unwrap();
    let handed: BTreeSet<_> = things.models.iter().map(|(id, _chain)| *id).collect();

    // The props come first; whatever a landmark or a rule stands in the chunk follows. A
    // prop the world scattered where a settlement now stands is left out.
    let props = things
      .things
      .iter()
      .filter(|thing| thing.model.0 < ModelBook::prop_count())
      .count();

    assert!(props <= records.len(), "chunk 6,{cy}");
    assert_eq!(
      handed.len(),
      things.models.len(),
      "a model handed over twice"
    );

    for thing in &things.things {
      assert!(
        handed.contains(&thing.model),
        "a thing of a model not handed over"
      );

      if thing.model.0 >= ModelBook::prop_count() {
        continue;
      }

      // Within its chunk, which is 320 m a side.
      assert!((0.0..320.0).contains(&thing.place[0]) && (0.0..320.0).contains(&thing.place[2]));
      // A unit quaternion about the vertical.
      let [x, y, z, w] = thing.turn;

      assert!(x == 0.0 && z == 0.0 && (y * y + w * w - 1.0).abs() < 1e-5);
    }

    swept += props;
  }

  // The column holds thousands of props: a sweep that read none proves nothing.
  assert!(swept > 5_000, "{swept} props swept");
}

#[test]
fn the_same_chunk_asked_twice_gives_the_same_things_and_shares_its_models() {
  let land = Land::new(meridian(), 1.0);
  let chunk = ChunkCoord { cx: 6, cy: 4 };
  let (first, second) = (land.chunk(chunk).unwrap(), land.chunk(chunk).unwrap());

  assert_eq!(first.things, second.things);

  for ((id, chain), (again, same)) in first.models.iter().zip(&second.models) {
    assert_eq!(id, again);
    // Built once, shared after.
    assert!(std::sync::Arc::ptr_eq(chain, same));
  }
}

#[test]
fn every_prop_individual_has_its_own_number_and_a_model_at_four_levels() {
  let book = ModelBook::new(1.0);
  let mut numbers = BTreeSet::new();

  for species in PropSpecies::ALL {
    for variant in 0..PROP_VARIANTS {
      let (id, chain) = book.prop(Prop { species, variant }).unwrap();

      assert!(numbers.insert(id), "{species:?} {variant} shares a number");
      // The finest level of everything has something to draw.
      assert!(
        chain.levels[0].triangle_count() > 0,
        "{species:?} {variant}"
      );
      // No level has more triangles than the one before it.
      let counts = chain.triangle_counts();

      assert!(
        counts.windows(2).all(|pair| pair[0] >= pair[1]),
        "{species:?}: {counts:?}"
      );
    }
  }

  assert_eq!(numbers.len(), 240);
  assert_eq!(ModelBook::prop_count(), 240);
}

#[test]
fn the_choices_about_the_land_are_read_and_checked() {
  let read = |arguments: &[&str]| Options::from_arguments(arguments.iter().map(|&a| a.to_owned()));
  let stock = read(&[]).unwrap().land;

  assert_eq!(
    (stock.quality, stock.detail, stock.bare),
    (1.0, DetailChoice::Own, false)
  );
  assert_eq!(
    (stock.model, stock.level, stock.turn_degrees),
    (None, None, 0.0)
  );

  let asked = read(&[
    "--quality",
    "2",
    "--detail",
    "0.5",
    "--bare",
    "--model",
    "prop/broadleaf_a",
    "--level",
    "3",
    "--turn",
    "45",
  ])
  .unwrap()
  .land;

  assert_eq!(
    (asked.quality, asked.detail, asked.bare),
    (2.0, DetailChoice::Fixed(0.5), true)
  );
  assert_eq!(
    read(&["--detail", "auto"]).unwrap().land.detail,
    DetailChoice::Steady
  );
  // The window steers its own detail; a bench and a screenshot keep the stock one.
  assert!(
    DetailChoice::Own.governor(true).is_some() && DetailChoice::Own.governor(false).is_none()
  );
  assert!(DetailChoice::Fixed(2.0).governor(true).is_none());
  assert!(DetailChoice::Steady.governor(false).is_some());
  assert_eq!(asked.model.as_deref(), Some("prop/broadleaf_a"));
  assert_eq!((asked.level, asked.turn_degrees), (Some(3), 45.0));

  for wrong in [
    &["--quality", "0"][..],
    &["--quality", "17"],
    &["--detail", "-1"],
    &["--detail", "5"],
    &["--detail", "often"],
    &["--level", "4"],
    &["--level", "1.5"],
    &["--model"],
  ] {
    let error = read(wrong).unwrap_err().to_string();

    assert!(
      error.contains(wrong[0]) && error.contains("expected"),
      "{error}"
    );
  }
}
