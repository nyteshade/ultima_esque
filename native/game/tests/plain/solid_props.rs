//! The solids of Meridian's own props: every trunk stops a walker at its bark, nothing
//! soft stops anybody, and every outline is of a thing that is drawn.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

use game::SolidChunk;
use models::{ColliderShape, Model, PropSpecies};
use render::{ChunkCoord, ModelId, ThingSource};

use super::land_solids::{AVATAR, EDGE, LAND, prop_of, radius_of, solids};
use crate::meridian::meridian;
use crate::places::{chunk_meters, chunks_across};

/// How many lone trunks the sweep tries before it stops: enough that every species and
/// most variants and sizes come up.
const MOST_TRUNKS: u32 = 500;

#[test]
fn a_walker_is_stopped_by_a_trunk_exactly_at_the_trunks_radius_and_its_own() {
  let solids = solids();
  let mut tried: BTreeMap<PropSpecies, BTreeSet<u32>> = BTreeMap::new();
  let (mut trunks, mut low, mut scales) = (0, 0, BTreeSet::new());
  let chunk = chunk_meters();
  let across = chunks_across().0;

  // Six chunks spread along a row, across forest, hills and coast, and the last chunk of
  // the row, at the east seam: the row a quarter of the way down the map first, and the
  // rows below it until enough lone trunks have been tried, however the world's forests
  // fall.
  let rows = chunks_across().1;
  let spread = (rows / 4..rows).flat_map(|cy| {
    (0..across)
      .step_by(usize::try_from(across / 5).unwrap())
      .chain([across - 1])
      .map(move |cx| (cx, cy))
  });

  for (cx, cy) in spread {
    if trunks > MOST_TRUNKS {
      break;
    }

    let things = LAND.chunk(ChunkCoord { cx, cy }).unwrap();
    // These solids are built where they are asked for, so every chunk is there.
    let outlines = solids
      .chunk(ChunkCoord { cx, cy }, ChunkCoord { cx, cy })
      .unwrap()
      .unwrap();
    let (west, north) = (f64::from(cx) * chunk, f64::from(cy) * chunk);

    for outline in outlines.outlines() {
      let thing = &things.things[usize::try_from(outline.thing.unwrap()).unwrap()];
      let Some((species, variant)) = prop_of(thing) else {
        continue;
      };

      if !matches!(outline.collider.shape, ColliderShape::Round { .. }) {
        continue;
      }

      let reach = radius_of(&outline.collider) + AVATAR.radius;
      // Only a trunk that stands alone shows its own edge: one with a neighbour in
      // reach is stopped at by the neighbour too.
      // A thing by the chunk's edge may have a neighbour in the next chunk.
      let inside = |along: f64| (5.0..chunk - 5.0).contains(&along);
      let alone = inside(outline.collider.x)
        && inside(outline.collider.z)
        && outlines.outlines().iter().all(|other| {
          std::ptr::eq(other, outline)
            || (other.collider.x - outline.collider.x).hypot(other.collider.z - outline.collider.z)
              > reach + radius_of(&other.collider) + AVATAR.radius + EDGE
        });

      if !alone {
        continue;
      }

      tried.entry(species).or_default().insert(variant);
      scales.insert(thing.scale.to_bits());
      trunks += 1;

      let feet = f64::from(thing.place[1]);

      // A stump or a stone no higher than a knee is stepped onto, not walked round.
      if outline.collider.height <= AVATAR.knee {
        let over = solids
          .first_hit(
            west + outline.collider.x,
            north + outline.collider.z,
            feet,
            &AVATAR,
          )
          .unwrap();

        assert_eq!(
          over, None,
          "{species:?} {variant}: stopped by what is under its knee"
        );
        low += 1;

        continue;
      }

      for step in 0..8 {
        let bearing = f64::from(step) / 8.0 * TAU;
        let at = |from_middle: f64| {
          solids
            .first_hit(
              west + outline.collider.x + bearing.sin() * from_middle,
              north + outline.collider.z + bearing.cos() * from_middle,
              feet,
              &AVATAR,
            )
            .unwrap()
        };

        assert_eq!(
          at(reach - EDGE).and_then(|hit| hit.thing),
          outline.thing,
          "{species:?} {variant} at scale {}: not stopped just inside its edge",
          thing.scale
        );
        assert_eq!(
          at(reach + EDGE),
          None,
          "{species:?} {variant} at scale {}: stopped by air",
          thing.scale
        );
      }
    }
  }

  let variants: usize = tried.values().map(BTreeSet::len).sum();

  assert!(tried.len() >= 6, "only {} species tried", tried.len());
  assert!(variants >= 15, "only {variants} individuals tried");
  assert!(scales.len() >= 15, "only {} scales tried", scales.len());
  assert!(trunks > MOST_TRUNKS, "only {trunks} lone trunks seen");
  assert!(low > 0, "no stump or stone under a knee was stepped over");
}

/// The chunk whose prop records hold the most of the world's models named `models`: found
/// by what the world scatters, so a new survey of it finds the same kind of ground.
fn richest_in(models: &[&str]) -> ChunkCoord {
  let world = meridian();
  let wanted: Vec<u16> = world
    .manifest
    .models
    .iter()
    .enumerate()
    .filter(|(_, name)| models.contains(&name.as_str()))
    .map(|(index, _)| u16::try_from(index).unwrap())
    .collect();
  let (across, down) = chunks_across();

  (0..down)
    .flat_map(|cy| (0..across).map(move |cx| ChunkCoord { cx, cy }))
    .max_by_key(|chunk| {
      world
        .chunk_props(chunk.cx, chunk.cy)
        .unwrap()
        .iter()
        .filter(|record| wanted.contains(&record.model))
        .count()
    })
    .unwrap()
}

#[test]
fn a_tuft_a_toadstool_and_a_fern_stop_nobody() {
  let solids = solids();
  let soft = [
    PropSpecies::TuftA,
    PropSpecies::TuftB,
    PropSpecies::DryTuftA,
    PropSpecies::ToadstoolA,
    PropSpecies::ToadstoolB,
    PropSpecies::FernA,
  ];
  let mut walked_through: BTreeMap<PropSpecies, usize> = BTreeMap::new();
  // The chunk the world scatters most tufts in, the one it scatters most toadstools in and
  // the one with the most ferns, by its own prop records.
  let chunks: BTreeSet<(u32, u32)> = [
    &["tuft_a", "tuft_b", "drytuft_a"][..],
    &["toadstool_a", "toadstool_b"],
    &["fern_a"],
  ]
  .into_iter()
  .map(|models| {
    let chunk = richest_in(models);

    (chunk.cx, chunk.cy)
  })
  .collect();

  for (cx, cy) in chunks {
    let chunk = ChunkCoord { cx, cy };
    let things = LAND.chunk(chunk).unwrap();
    let outlines = solids.chunk(chunk, chunk).unwrap().unwrap();
    let solid: BTreeSet<u32> = outlines
      .outlines()
      .iter()
      .filter_map(|one| one.thing)
      .collect();

    for (index, thing) in things.things.iter().enumerate() {
      let Some((species, _variant)) = prop_of(thing) else {
        continue;
      };

      if !soft.contains(&species) {
        continue;
      }

      assert!(
        !solid.contains(&u32::try_from(index).unwrap()),
        "a {species:?} has an outline"
      );

      // Standing in the very middle of it, nothing of it stops the walker (a trunk
      // beside it may).
      let hit = solids
        .first_hit(
          f64::from(cx) * chunk_meters() + f64::from(thing.place[0]),
          f64::from(cy) * chunk_meters() + f64::from(thing.place[2]),
          f64::from(thing.place[1]),
          &AVATAR,
        )
        .unwrap();

      assert_ne!(
        hit.and_then(|hit| hit.thing),
        Some(u32::try_from(index).unwrap())
      );
      *walked_through.entry(species).or_default() += 1;
    }
  }

  let kinds = |names: &[PropSpecies]| -> usize {
    names
      .iter()
      .map(|name| walked_through.get(name).copied().unwrap_or(0))
      .sum()
  };

  assert!(kinds(&soft[0..3]) > 100, "tufts: {walked_through:?}");
  assert!(kinds(&soft[3..5]) > 10, "toadstools: {walked_through:?}");
  assert!(kinds(&soft[5..6]) > 10, "ferns: {walked_through:?}");
}

#[test]
fn every_outline_the_land_yields_is_an_outline_of_a_thing_it_draws_where_it_draws_it() {
  let world = meridian();
  let (mut chunks, mut things_swept, mut outlines_swept) = (0, 0, 0);

  // Two rows of chunks right across the map and two columns right down it, a quarter and
  // eleven sixteenths of the way across and down.
  let (across, down) = chunks_across();
  let rows = [down / 4, down * 11 / 16];
  let columns = [across * 6 / 16, across * 13 / 16];
  let swept: BTreeSet<(u32, u32)> = (0..across)
    .flat_map(|cx| rows.map(|cy| (cx, cy)))
    .chain((0..down).flat_map(|cy| columns.map(|cx| (cx, cy))))
    .collect();

  for &(cx, cy) in &swept {
    let chunk = ChunkCoord { cx, cy };
    let things = LAND.chunk(chunk).unwrap();
    let outlines = SolidChunk::of(&things, &[], chunk, chunk_meters()).unwrap();
    let models: BTreeMap<ModelId, &Model> = things
      .models
      .iter()
      .map(|(id, chain)| (*id, &chain.levels[0]))
      .collect();
    let mut expected = 0;

    for thing in &things.things {
      expected += models[&thing.model].colliders.len();
    }

    assert_eq!(outlines.outlines().len(), expected, "chunk {cx},{cy}");

    let mut seen: BTreeMap<u32, usize> = BTreeMap::new();

    for outline in outlines.outlines() {
      let thing = &things.things[usize::try_from(outline.thing.unwrap()).unwrap()];
      let own = &models[&thing.model].colliders;
      let which = seen.entry(outline.thing.unwrap()).or_default();
      let collider = &own[*which];
      let scale = f64::from(thing.scale);

      *which += 1;

      // A prop's outline is round and over its model's middle: where the thing is
      // drawn, as wide as its model says at the size it is drawn, from its foot up.
      if prop_of(thing).is_some() {
        assert_eq!((collider.x, collider.z), (0.0, 0.0));
        assert!((outline.collider.x - f64::from(thing.place[0])).abs() < EDGE);
        assert!((outline.collider.z - f64::from(thing.place[2])).abs() < EDGE);
        assert!((radius_of(&outline.collider) - radius_of(collider) * scale).abs() < EDGE);
      }

      assert!(
        (outline.collider.base - (f64::from(thing.place[1]) + collider.base * scale)).abs() < EDGE
      );
      assert!((outline.collider.height - collider.height * scale).abs() < EDGE);
    }

    chunks += 1;
    things_swept += things.things.len();
    outlines_swept += expected;
  }

  // Two whole rows and two whole columns, less the four chunks where they cross.
  assert_eq!(chunks, 2 * (across + down) - 4);
  assert_eq!(usize::try_from(chunks).unwrap(), swept.len());
  assert!(things_swept > 20_000, "{things_swept} things swept");
  assert!(outlines_swept > 2_000, "{outlines_swept} outlines swept");
  assert_eq!(
    chunk_meters().to_bits(),
    (f64::from(world.manifest.chunk_tiles) * world.manifest.tile_size_meters).to_bits()
  );
}
