//! `rules::audio` listener against `renderer/audio/listener.js`, over the made-up world.
//! Everything is compared bit for bit: the rule is plain arithmetic and lookups.

use super::super::support::MadeUpWorld;
use super::values::optional;
use fixture_support::{Fixture, JsValue};
use rules::audio::{IndoorListener, OutdoorListener, SoundScene, listen_indoors, listen_outdoors};

/// Cases in the `listenOutdoors` group of `audio-listener.json`, as the generator reports
/// them.
const LISTEN_OUTDOORS_CASES: usize = 1287;
/// Cases in the `listenIndoors` group.
const LISTEN_INDOORS_CASES: usize = 1576;

/// What both listeners answer, as the JavaScript writes it: a scene without the frogs
/// and the dawn chorus, which only the listener out in the world tells of.
fn heard(scene: &SoundScene) -> [(&'static str, JsValue); 11] {
  [
    ("speed", scene.speed.into()),
    ("onFoot", scene.on_foot.into()),
    ("surface", scene.surface.name().into()),
    ("rain", scene.rain.into()),
    ("wind", scene.wind.into()),
    ("surf", scene.surf.into()),
    ("underwater", scene.underwater.into()),
    ("sheltered", scene.sheltered.into()),
    ("day", scene.day.into()),
    ("life", scene.life.into()),
    ("fire", scene.fire.into()),
  ]
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("audio-listener").group_names(),
    ["listenIndoors", "listenOutdoors"]
  );
}

#[test]
fn the_listener_out_in_the_world_hears_the_same() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("audio-listener").check("listenOutdoors", LISTEN_OUTDOORS_CASES, |args| {
    let scene = listen_outdoors(
      &sampler,
      &OutdoorListener {
        x: args[0].number(),
        y: args[1].number(),
        sea_level: args[2].number(),
        speed: args[3].number(),
        flying: args[4].boolean(),
        swimming: args[5].boolean(),
        tile_size: args[6].number(),
        terrain: args[7].text(),
        freezing: args[8].boolean(),
        underwater: args[9].boolean(),
        fall: args[10].number(),
        wind: args[11].number(),
        day: args[12].number(),
        hour: args[13].number(),
        // No fire told of is no fire, as the JavaScript's default has it.
        fire: optional(&args[14]).unwrap_or(0.0),
      },
    );

    JsValue::Object(
      heard(&scene)
        .into_iter()
        .chain([
          ("frogs", scene.frogs.into()),
          ("chorus", scene.chorus.into()),
        ])
        .map(|(key, value)| (key.to_owned(), value))
        .collect(),
    )
  });
}

#[test]
fn the_listener_inside_a_place_hears_the_same() {
  Fixture::tracked("audio-listener").check("listenIndoors", LISTEN_INDOORS_CASES, |args| {
    let scene = listen_indoors(&IndoorListener {
      // A place that does not say it is under the sky is under a roof.
      outdoor: !args[0].is_missing() && args[0].boolean(),
      title: args[1].text(),
      speed: args[2].number(),
      fall: args[3].number(),
      wind: args[4].number(),
      day: args[5].number(),
      hour: args[6].number(),
      freezing: args[7].boolean(),
      hearth: args[8].boolean(),
    });

    JsValue::object(heard(&scene))
  });
}
