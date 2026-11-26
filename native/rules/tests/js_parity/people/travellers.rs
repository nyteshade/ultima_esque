//! `rules::people` travellers against `renderer/people/road-walkers.js`, over the made-up
//! world with its meadows and fields made road and bridge.
//!
//! Where a traveller walks is plain arithmetic, but which way they face is an
//! arctangent and their fire flares by sines and burns a sine and a cosine in front of
//! them, so the journeys are compared within the one tolerance of `Fixture::check_close`.

use super::super::support::{MadeUpWorld, or_null};
use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::people::{
  ASLEEP_LEAN, ASLEEP_LIFT, CAMPERS, CLOAKS, COMPANY, HAIR, HOSE, RoadWalkers, Walker,
};
use world::Manifest;

/// Scripted journeys in the `journeys` group of `travellers.json`.
const JOURNEYS: usize = 5;
/// Scripted runs in the `oddJourneys` group: the frames no journey holds, and two dusks.
const ODD_RUNS: usize = 3;
/// Scripted waits on sparse roads in the `waits` group.
const WAITS: usize = 6;

/// A count as the number JavaScript holds it as.
fn number(count: u64) -> f64 {
  f64::from(u32::try_from(count).unwrap())
}

/// A pair of numbers as JavaScript lists it.
fn pair(pair: [f64; 2]) -> JsValue {
  pair.into_iter().map(JsValue::from).collect()
}

/// Everything about a traveller, in the order travellers.cases.mjs records it.
fn listed(walker: &Walker) -> JsValue {
  let look = &walker.look;
  let looks: JsValue = [
    hex_text(look.tunic).as_str().into(),
    hex_text(look.cloak).as_str().into(),
    hex_text(look.hose).as_str().into(),
    or_null(look.hair.map(|hair| JsValue::from(hex_text(hair).as_str()))),
    look.hat.id().into(),
    or_null(look.girth.map(JsValue::from)),
    or_null(look.height.map(JsValue::from)),
  ]
  .into_iter()
  .collect::<JsValue>();
  let fire = walker.fire.map_or(JsValue::Null, |fire| {
    [
      fire.burning.into(),
      fire.x.into(),
      fire.y.into(),
      fire.z.into(),
      fire.light.into(),
      fire.flame.into_iter().map(JsValue::from).collect(),
    ]
    .into_iter()
    .collect::<JsValue>()
  });
  let mule = walker.mule.map_or(JsValue::Null, |mule| {
    [
      mule.x,
      mule.y,
      mule.stride,
      mule.turn,
      mule.px,
      mule.py,
      mule.pz,
      mule.swing,
    ]
    .into_iter()
    .map(JsValue::from)
    .collect()
  });

  [
    number(walker.id).into(),
    looks,
    walker.x.into(),
    walker.y.into(),
    pair(walker.from),
    pair(walker.to),
    walker.pace.into(),
    walker.turn.into(),
    walker.px.into(),
    walker.py.into(),
    walker.pz.into(),
    walker.speed.into(),
    walker.seated.into(),
    walker.asleep.into(),
    fire,
    mule,
  ]
  .into_iter()
  .collect::<JsValue>()
}

/// Plays the frames of a fixture case over the made-up world, with the map's side the case
/// gives the manifest and the terrains the case renames (meadows and fields made road and
/// bridge, say) renamed. After each frame: who is near the avatar, as `[x, y]` or `null`; how loud the
/// nearest fire is there; and, after each recorded frame, every traveller.
fn played(world: &MadeUpWorld, args: &[JsValue]) -> JsValue {
  let sampler = world.sampler();
  let mut manifest = Manifest {
    width_tiles: args[0].count(),
    height_tiles: args[0].count(),
    ..world.manifest.clone()
  };

  // All at once, as the fixture renames them: a terrain made road is not then made track.
  for terrain in &mut manifest.terrains {
    let renamed = args[1]
      .list()
      .iter()
      .map(JsValue::list)
      .find(|renaming| renaming[0].text() == terrain.id);

    if let Some(renaming) = renamed {
      renaming[1].text().clone_into(&mut terrain.id);
    }
  }

  let record_every = usize::try_from(args[3].count()).unwrap();
  let mut walkers = RoadWalkers::new(&manifest, &sampler, |x, y| sampler.height_at(x, y));

  args[2]
    .list()
    .iter()
    .enumerate()
    .map(|(at, frame)| {
      let frame = frame.list();
      let avatar = [frame[1].number(), frame[2].number()];

      walkers.update(
        frame[0].number(),
        avatar,
        frame[3].number(),
        frame[4].number(),
        frame[5].number(),
      );

      let near = walkers
        .near(avatar[0], avatar[1])
        .map_or(JsValue::Null, |spot| pair([spot.x, spot.y]));
      let out = if at % record_every == 0 {
        walkers.walkers().iter().map(listed).collect()
      } else {
        JsValue::Null
      };

      [near, walkers.fireside(avatar[0], avatar[1]).into(), out]
        .into_iter()
        .collect::<JsValue>()
    })
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("travellers").group_names(),
    ["journeys", "oddJourneys", "waits"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("travellers").extra("constants");
  let texts = |name: &str| -> Vec<String> {
    constants
      .field(name)
      .list()
      .iter()
      .map(|text| text.text().to_owned())
      .collect()
  };

  assert_eq!(
    usize::try_from(constants.field("COMPANY").count()).unwrap(),
    COMPANY
  );
  assert_eq!(
    usize::try_from(constants.field("CAMPERS").count()).unwrap(),
    CAMPERS
  );
  assert_eq!(
    texts("CLOAKS"),
    CLOAKS.into_iter().map(hex_text).collect::<Vec<_>>()
  );
  assert_eq!(
    texts("HAIR"),
    HAIR.into_iter().map(hex_text).collect::<Vec<_>>()
  );
  assert_eq!(constants.field("HOSE").text(), hex_text(HOSE));
  assert_eq!(
    constants.field("ASLEEP_LIFT").number().to_bits(),
    ASLEEP_LIFT.to_bits()
  );
  assert_eq!(
    constants.field("ASLEEP_LEAN").number().to_bits(),
    ASLEEP_LEAN.to_bits()
  );
}

#[test]
fn travellers_appear_walk_camp_sleep_and_go_the_same() {
  let world = MadeUpWorld::read();

  Fixture::tracked("travellers").check_close("journeys", JOURNEYS, |args| played(&world, args));
}

#[test]
fn travellers_cope_with_frames_no_journey_holds_the_same() {
  let world = MadeUpWorld::read();

  Fixture::tracked("travellers").check_close("oddJourneys", ODD_RUNS, |args| played(&world, args));
}

#[test]
fn a_look_for_a_traveller_tries_as_many_tiles() {
  let world = MadeUpWorld::read();

  Fixture::tracked("travellers").check_close("waits", WAITS, |args| played(&world, args));
}
