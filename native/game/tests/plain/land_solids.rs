//! Where the land is solid to someone walking: the outlines of what is drawn, and nothing
//! else.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::{Arc, LazyLock};

use game::{Land, LandSolids, ModelBook, SolidChunk, Walker};
use models::{Collider, ColliderShape, LodChain, Model, PROP_VARIANTS, PropSpecies};
use render::{ChunkCoord, ChunkThings, ModelId, PlacedThing, RenderError, ThingSource};

use crate::meridian::meridian;

/// Side of one of Meridian's chunks, in meters: 32 tiles of 10 m.
const CHUNK: f64 = 320.0;

/// Side of Meridian, in meters: 512 tiles of 10 m.
const MAP: f64 = 5120.0;

/// How far either side of an outline's edge a walker is stood to find the edge, in
/// meters: a hundredth of a millimeter. A prop's place is kept in single precision,
/// which at 320 m is good to 0.03 mm, and the outline is worked out in double from it.
const EDGE: f64 = 1e-5;

/// The avatar as the solids meet it.
const AVATAR: Walker = Walker::AVATAR;

/// Meridian's land, with its models built once for every test here.
static LAND: LazyLock<Arc<Land>> = LazyLock::new(|| Arc::new(Land::new(meridian(), 1.0)));

/// Meridian's land as a source of things.
fn land() -> Arc<dyn ThingSource> {
  Arc::<Land>::clone(&LAND)
}

/// The solids of Meridian's land.
fn solids() -> LandSolids {
  LandSolids::new(&meridian(), land(), None)
}

/// Which prop species and which individual a thing is drawn from, by its model's number
/// in the book; `None` for anything that is not a prop.
fn prop_of(thing: &PlacedThing) -> Option<(PropSpecies, u32)> {
  (thing.model.0 < ModelBook::prop_count()).then(|| {
    (
      PropSpecies::ALL[usize::try_from(thing.model.0 / PROP_VARIANTS).unwrap()],
      thing.model.0 % PROP_VARIANTS,
    )
  })
}

/// The radius of a round collider, and for a rectangle that of the circle round it.
fn radius_of(collider: &Collider) -> f64 {
  match collider.shape {
    ColliderShape::Round { radius } => radius,
    ColliderShape::Rect {
      half_width,
      half_depth,
    } => half_width.hypot(half_depth),
  }
}

/// A source that stands the same things in one chunk and nothing anywhere else.
struct OneChunk {
  /// The chunk.
  chunk: ChunkCoord,
  /// What stands in it.
  things: ChunkThings,
}

impl ThingSource for OneChunk {
  fn chunk(&self, chunk: ChunkCoord) -> Result<ChunkThings, RenderError> {
    Ok(if chunk == self.chunk {
      self.things.clone()
    } else {
      ChunkThings::default()
    })
  }
}

/// One thing of model 0, whose only outline is `collider`, standing in `chunk`.
fn one_thing(chunk: ChunkCoord, collider: Collider, thing: PlacedThing) -> LandSolids {
  let model = Model {
    colliders: vec![collider],
    ..Model::new()
  };
  let chain = LodChain {
    levels: [model.clone(), model.clone(), model.clone(), model],
  };

  LandSolids::new(
    &meridian(),
    Arc::new(OneChunk {
      chunk,
      things: ChunkThings {
        things: vec![thing],
        models: vec![(ModelId(0), Arc::new(chain))],
      },
    }),
    None,
  )
}

/// A thing of model 0 at a place in its chunk, turned about the vertical and scaled.
fn thing_at(place: [f32; 3], turn: f64, scale: f32) -> PlacedThing {
  PlacedThing {
    model: ModelId(0),
    place,
    turn: PlacedThing::turned_about_vertical(turn),
    scale,
    tint: [1.0; 3],
    leaf_tint: [1.0; 3],
    phase: 0.0,
    casts_shadow: true,
  }
}

#[test]
fn a_walker_is_stopped_by_a_trunk_exactly_at_the_trunks_radius_and_its_own() {
  let solids = solids();
  let mut tried: BTreeMap<PropSpecies, BTreeSet<u32>> = BTreeMap::new();
  let (mut trunks, mut low, mut scales) = (0, 0, BTreeSet::new());

  // A row of chunks across forest, hills and coast, the first and the last at the seam.
  for cx in [0, 3, 6, 9, 12, 15] {
    let chunk = ChunkCoord { cx, cy: 4 };
    let things = LAND.chunk(chunk).unwrap();
    let outlines = solids.chunk(chunk).unwrap();
    let (west, north) = (f64::from(cx) * CHUNK, 4.0 * CHUNK);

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
      let inside = |along: f64| (5.0..CHUNK - 5.0).contains(&along);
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
  assert!(trunks > 500, "only {trunks} lone trunks seen");
  assert!(low > 0, "no stump or stone under a knee was stepped over");
}

#[test]
fn an_outline_is_turned_scaled_and_set_down_as_its_thing_is() {
  // A wall two meters east of its model's middle, two meters long east to west and one
  // deep, from the model's ground up to 3 m; drawn at twice the size, a quarter turn
  // round (which carries the model's east to the north), at 100 m, 100 m, 50 m up.
  let chunk = ChunkCoord { cx: 5, cy: 7 };
  let solids = one_thing(
    chunk,
    Collider::rect(2.0, 0.0, 1.0, 0.5, 3.0),
    thing_at([100.0, 50.0, 100.0], FRAC_PI_2, 2.0),
  );
  let (west, north) = (5.0 * CHUNK + 100.0, 7.0 * CHUNK + 100.0);
  let stopped =
    |east: f64, south: f64, feet: f64| solids.first_hit(west + east, north + south, feet, &AVATAR);

  // Its middle is now 4 m north; it runs 4 m north to south and 2 m east to west.
  assert!(stopped(0.0, -4.0, 50.0).unwrap().is_some());
  assert!(
    stopped(0.0, -4.0 - 2.0 - AVATAR.radius + EDGE, 50.0)
      .unwrap()
      .is_some()
  );
  assert!(
    stopped(0.0, -4.0 - 2.0 - AVATAR.radius - EDGE, 50.0)
      .unwrap()
      .is_none()
  );
  assert!(
    stopped(1.0 + AVATAR.radius - EDGE, -4.0, 50.0)
      .unwrap()
      .is_some()
  );
  assert!(
    stopped(1.0 + AVATAR.radius + EDGE, -4.0, 50.0)
      .unwrap()
      .is_none()
  );
  // Where it would be unturned, or unscaled, there is nothing.
  assert!(stopped(4.0, 0.0, 50.0).unwrap().is_none());
  assert!(stopped(2.0, 0.0, 50.0).unwrap().is_none());

  // The way out of it is the shortest: east from just inside its east face.
  let hit = stopped(1.0, -4.0, 50.0).unwrap().unwrap();

  assert!((hit.way_out[0] - AVATAR.radius).abs() < EDGE && hit.way_out[1].abs() < EDGE);
  assert_eq!(hit.thing, Some(0));
}

#[test]
fn what_is_lower_than_a_knee_is_stepped_over_and_what_is_above_the_head_walked_under() {
  let chunk = ChunkCoord { cx: 2, cy: 2 };
  // A beam from 2 m to 2.4 m above its model's ground, standing on ground 10 m up.
  let beam = Collider {
    base: 2.0,
    height: 0.4,
    ..Collider::rect(0.0, 0.0, 3.0, 0.2, 0.0)
  };
  let solids = one_thing(chunk, beam, thing_at([50.0, 10.0, 50.0], 0.0, 1.0));
  let under = |feet: f64| {
    solids
      .first_hit(2.0 * CHUNK + 50.0, 2.0 * CHUNK + 50.0, feet, &AVATAR)
      .unwrap()
      .is_some()
  };

  // The avatar is 1.75 m tall: under a beam at 2 m it walks; on a bank 0.3 m higher its
  // head meets it; from a floor above the beam's top less a knee (0.5 m) it steps over.
  assert!(!under(10.0));
  assert!(!under(10.0 + 2.0 - 1.75 - EDGE));
  assert!(under(10.0 + 2.0 - 1.75 + EDGE));
  assert!(under(11.0));
  assert!(under(10.0 + 2.4 - 0.5 - EDGE));
  assert!(!under(10.0 + 2.4 - 0.5 + EDGE));
}

#[test]
fn a_thing_at_the_maps_seam_stops_a_walker_on_either_side_of_it_and_on_any_copy_of_the_map() {
  // A boulder 1 m through, its middle 0.2 m inside the map's west edge and its north.
  let solids = one_thing(
    ChunkCoord { cx: 0, cy: 0 },
    Collider::round(0.0, 0.0, 0.5, 1.5),
    thing_at([0.2, 0.0, 0.2], 0.0, 1.0),
  );
  let reach = 0.5 + AVATAR.radius;
  let stopped = |east: f64, south: f64| solids.first_hit(east, south, 0.0, &AVATAR).unwrap();

  // From the far side of the seam: the last chunk east, the last south, and the corner.
  for (east, south) in [
    (0.2 - reach + EDGE, 0.2),
    (0.2, 0.2 - reach + EDGE),
    (0.2 - 0.5, 0.2 - 0.5),
  ] {
    assert!(east < 0.0 || south < 0.0);

    // The place itself, and the same place on the copies of the map around.
    for (copies_east, copies_south) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (-2.0, 3.0)] {
      assert!(
        stopped(east + copies_east * MAP, south + copies_south * MAP).is_some(),
        "not stopped at {east}, {south} on copy {copies_east}, {copies_south}"
      );
    }
  }

  assert!(stopped(0.2 - reach - EDGE, 0.2).is_none());
  assert!(stopped(MAP + 0.2 - reach - EDGE, 0.2).is_none());
  assert!(stopped(0.2, MAP + 0.2 + reach + EDGE).is_none());

  // The real map: a trunk of its first column of chunks stops a walker a whole map east
  // and a whole map west of where it is drawn.
  let real = self::solids();
  let chunk = ChunkCoord { cx: 0, cy: 6 };
  let outlines = real.chunk(chunk).unwrap();
  let things = LAND.chunk(chunk).unwrap();
  let outline = outlines.outlines().first().expect("chunk 0,6 has trunks");
  let feet = f64::from(things.things[usize::try_from(outline.thing.unwrap()).unwrap()].place[1]);
  let (east, south) = (outline.collider.x, 6.0 * CHUNK + outline.collider.z);

  for copy in [-1.0, 0.0, 1.0] {
    assert!(
      real
        .first_hit(east + copy * MAP, south, feet, &AVATAR)
        .unwrap()
        .is_some()
    );
  }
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

  for (cx, cy) in [
    (6, 4),
    (6, 5),
    (6, 6),
    (7, 4),
    (7, 5),
    (9, 8),
    (3, 9),
    (12, 6),
  ] {
    let chunk = ChunkCoord { cx, cy };
    let things = LAND.chunk(chunk).unwrap();
    let outlines = solids.chunk(chunk).unwrap();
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
          f64::from(cx) * CHUNK + f64::from(thing.place[0]),
          f64::from(cy) * CHUNK + f64::from(thing.place[2]),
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

  // Two rows of chunks right across the map and two columns right down it.
  for (cx, cy) in (0..16)
    .flat_map(|along| [(along, 4), (along, 11), (6, along), (13, along)])
    .collect::<BTreeSet<(u32, u32)>>()
  {
    let chunk = ChunkCoord { cx, cy };
    let things = LAND.chunk(chunk).unwrap();
    let outlines = SolidChunk::of(&things, &[], chunk, CHUNK).unwrap();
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

  assert_eq!(chunks, 60);
  assert!(things_swept > 20_000, "{things_swept} things swept");
  assert!(outlines_swept > 2_000, "{outlines_swept} outlines swept");
  assert_eq!(world.manifest.chunk_tiles, 32);
}

#[test]
fn outlines_are_worked_out_near_the_walker_and_let_go_behind_it() {
  let solids = solids();

  assert_eq!(solids.chunks_held(), 0);
  solids.first_hit(1755.0, 1790.0, 0.0, &AVATAR).unwrap();
  // The walker's own chunk and the eight round it.
  assert_eq!(solids.chunks_held(), 9);

  // Walking east across four chunks: never more than the five-by-five round the walker.
  for meters in 0..128 {
    solids
      .first_hit(1755.0 + f64::from(meters) * 10.0, 1790.0, 0.0, &AVATAR)
      .unwrap();
    assert!(solids.chunks_held() <= 25);
  }

  // And across the seam, by way of the map's far edge.
  solids.first_hit(-5.0, 1790.0, 0.0, &AVATAR).unwrap();
  solids.first_hit(5.0, 1790.0, 0.0, &AVATAR).unwrap();
  assert!(solids.chunks_held() <= 25);
}
