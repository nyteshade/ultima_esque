//! The gates of the real Meridian world: `rules::waystone_gates` and
//! `rules::gate_crossing` against the JavaScript over the world file itself, with the
//! real collision deciding where a traveller can be set down.
//!
//! Every waystone is arrived at from every side. Where they are set down comes of
//! `Math.sin` and `Math.cos`, so the spots are compared within the one tolerance of
//! `Fixture::check_close`; the rings and where each gate leads are exact.

use std::path::Path;

use super::land_values::{named, position};
use fixture_support::{Fixture, JsValue, repository_root};
use rules::Collision;
use rules::daylight::LUNAR_DAYS;
use rules::gate_crossing::{GATE_RADIUS, arrival_ground, arrival_spot};
use rules::waystone_gates::{gate_destination, gate_rings};
use std::f64::consts::PI;
use world::js_number::{hypot, to_uint32};
use world::{World, WorldSampler};

/// Waystones of Meridian, and the nights of its moon's month.
const STONES: usize = 16;
/// See [`STONES`].
const NIGHTS: usize = 8;

/// Ways a traveller is brought to each stone in the fixture, evenly round it. Same value
/// as `SIDES` in `waystone-arrivals.cases.mjs`.
const SIDES: u32 = 24;

/// The world the fixture was made over, loaded with its checksums verified.
fn fixture_world(fixture: &Fixture) -> World {
  let folder = repository_root().join(Path::new(fixture.extra("worldDir").text()));
  let world = World::load(&folder).unwrap();
  let hashes = fixture.extra("worldFiles");
  let files = &world.manifest.files;

  // The fixture is only the specification of this world: a rebuilt world needs
  // `npm run fixtures` again.
  for (name, entry) in [
    ("heights", &files.heights),
    ("materials", &files.materials),
    ("walk", &files.walk),
    ("props", &files.props),
  ] {
    assert_eq!(
      hashes.field(name).text(),
      entry.sha256,
      "the fixture was made over another {name} file: run \"npm run fixtures\""
    );
  }

  world
}

#[test]
fn the_gates_of_meridian_join_the_same_stones_and_set_travellers_down_on_the_same_spots() {
  let fixture = Fixture::untracked("waystone-arrivals");
  let world = fixture_world(&fixture);
  let sampler = WorldSampler::new(&world).unwrap();
  let collision = Collision::new(&world, &sampler).unwrap();
  let manifest = &world.manifest;
  let month = to_uint32(LUNAR_DAYS);
  let rings = gate_rings(&manifest.landmarks, month);
  let standable =
    |x: f64, y: f64| arrival_ground(manifest, &sampler, x, y) && !collision.blocked(&sampler, x, y);

  assert_eq!(fixture.extra("month").count(), month);
  assert_eq!(
    fixture.group_names(),
    ["arrivalSpot", "gateDestination", "stones"]
  );
  assert_eq!(
    (rings.stones.len(), rings.ring_count, rings.ring_size),
    (STONES, 2, month)
  );

  fixture.check("stones", 1, |_| {
    rings
      .stones
      .iter()
      .map(|stone| JsValue::from(stone.name.as_str()))
      .collect()
  });
  fixture.check("gateDestination", STONES * NIGHTS, |args| {
    gate_destination(&rings, args[0].count() as usize, Some(args[1].count()))
      .map_or(JsValue::Number(-1.0), position)
  });
  fixture.check_close("arrivalSpot", STONES * SIDES as usize, |args| {
    let stone = &rings.stones[args[0].count() as usize];
    let heading = args[1].number() / f64::from(SIDES) * PI * 2.0;
    let spot = arrival_spot(
      manifest.tile_size_meters,
      (stone.x, stone.y),
      heading,
      standable,
    )
    .expect("somewhere to stand at every waystone of Meridian");
    let meters = hypot(spot.x - stone.x, spot.y - stone.y) * manifest.tile_size_meters;

    // The same family as a visitor set down inside a pillar: wherever a gate sets a
    // traveller down, they can stand there and are clear of the gate itself.
    assert!(standable(spot.x, spot.y) && meters > GATE_RADIUS);

    named(vec![
      ("x", spot.x.into()),
      ("y", spot.y.into()),
      ("heading", spot.heading.into()),
    ])
  });
}
