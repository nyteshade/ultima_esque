//! Every model in the catalog, at every level of detail.

use models::{Lod, catalog, model_names, named_lods};

use crate::support::assert_sound;

#[test]
fn every_model_at_every_level_is_a_sound_mesh_that_is_not_empty() {
  let names = model_names();
  let mut built = 0;

  for name in &names {
    let chain = named_lods(name, 1.0).expect("a model for every name");
    let counts = chain.triangle_counts();

    for lod in Lod::ALL {
      let model = chain.level(lod);

      assert_sound(&format!("{name} at {lod:?}"), model);
      assert!(model.triangle_count() > 0, "{name} at {lod:?} is empty");
      built += 1;
    }

    assert!(
      counts.windows(2).all(|pair| pair[0] >= pair[1]),
      "{name}: triangle counts {counts:?} rise with distance"
    );
  }

  // 30 props, 30 pieces of furniture, 10 landmarks, 13 yard things, 16 buildings, 2
  // dungeons and 5 settlements.
  assert_eq!(names.len(), 106, "models in the catalog");
  assert_eq!(built, names.len() * 4, "models built");
}

#[test]
fn the_catalog_lists_every_model_with_its_cost_at_each_level_and_its_size() {
  let entries = catalog(1.0);

  assert_eq!(entries.len(), model_names().len());

  for entry in &entries {
    assert!(
      entry.triangles[0] > 0 && entry.size.iter().all(|&side| side > 0.0),
      "{}",
      entry.name
    );
  }

  // Twice the quality buys more triangles where there are round things to cut finer.
  let finer = catalog(2.0);
  let more = entries
    .iter()
    .zip(&finer)
    .filter(|(stock, fine)| fine.triangles[0] > stock.triangles[0])
    .count();

  assert!(
    more > entries.len() / 2,
    "only {more} models gained detail from more quality"
  );
}
