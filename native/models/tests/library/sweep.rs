//! Every model in the catalog, at every level of detail.

use models::{
  BuildingKind, DungeonKind, Lod, Monument, Piece, PropSpecies, SiteKind, YardItem, catalog,
  model_names, named_lods,
};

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

  // One of every prop, piece of furniture, landmark, yard thing, building, dungeon and
  // settlement: counted from each family's own list, so a family that grows is swept
  // without this number being retyped by whoever adds to it.
  let listed = PropSpecies::ALL.len()
    + Piece::SAMPLES.len()
    + Monument::ALL.len()
    + YardItem::SAMPLES.len()
    + BuildingKind::ALL.len()
    + DungeonKind::ALL.len()
    + SiteKind::ALL.len();

  assert!(listed >= 110, "only {listed} models listed");
  assert_eq!(names.len(), listed, "models in the catalog");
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
    // Every rung the renderer walks to as a thing goes farther off costs no more than
    // the one before it.
    assert!(
      entry.rungs.windows(2).all(|pair| pair[1] <= pair[0]),
      "{}: triangles rise with distance: {:?}",
      entry.name,
      entry.rungs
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
