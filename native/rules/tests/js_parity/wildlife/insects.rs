//! `rules::wildlife` insects against `renderer/wildlife/insect-swarm.js`, over the ground
//! of the made-up world.
//!
//! An insect's place is sines and cosines of its own time and a firefly's light a power
//! of one, so the walks are compared within the one tolerance of `Fixture::check_close`.
//! `insectsWanted` is plain arithmetic and is held bit for bit.

use super::super::support::MadeUpWorld;
use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::wildlife::{
  GLOW_COLOR, GROWTH, InsectSwarm, SWARM, SWARM_RANGE, SwarmAir, WING_COLORS, insects_wanted,
};

/// Cases in the `insectsWanted` group of `insects.json`, as the generator reports them.
const WANTED_CASES: usize = 476;
/// Scripted walks in the `walks` group.
const WALKS: usize = 3;
/// Scripted runs in the `oddWalks` group.
const ODD_RUNS: usize = 1;

/// Plays the frames of a fixture case over the made-up world's ground and gives
/// `[visible, night, insects]` after each recorded frame, every insect as
/// `[x, y, z, width, height, depth]`.
fn played(world: &MadeUpWorld, args: &[JsValue]) -> JsValue {
  let sampler = world.sampler();
  let tile = world.manifest.tile_size_meters;
  let ground_at = |x: f64, z: f64| sampler.height_at(x / tile, z / tile) * tile;
  let record_every = usize::try_from(args[1].count()).unwrap();
  // How far the fixture's map runs before it repeats, east and south, in meters.
  let map = [args[2].list()[0].number(), args[2].list()[1].number()];
  let mut swarm = InsectSwarm::new(map);
  let mut recorded = Vec::new();

  for (at, frame) in args[0].list().iter().enumerate() {
    let frame = frame.list();
    let shown = swarm.step(
      frame[0].number(),
      &SwarmAir {
        avatar: [frame[1].number(), frame[2].number()],
        terrain: frame[3].text(),
        day: frame[4].number(),
        calm: frame[5].number(),
      },
      ground_at,
    );

    if at % record_every == 0 {
      let insects: JsValue = shown
        .insects
        .into_iter()
        .map(|insect| {
          [
            insect.x,
            insect.y,
            insect.z,
            insect.width,
            insect.height,
            insect.depth,
          ]
          .into_iter()
          .map(JsValue::from)
          .collect()
        })
        .collect::<JsValue>();

      recorded.push(
        [shown.visible.into(), shown.night.into(), insects]
          .into_iter()
          .collect::<JsValue>(),
      );
    }
  }

  recorded.into_iter().collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("insects").group_names(),
    ["insectsWanted", "oddWalks", "walks"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("insects").extra("constants");
  let texts = |name: &str| -> Vec<String> {
    constants
      .field(name)
      .list()
      .iter()
      .map(|text| text.text().to_owned())
      .collect()
  };

  assert_eq!(
    usize::try_from(constants.field("SWARM").count()).unwrap(),
    SWARM
  );
  assert_eq!(
    constants.field("SWARM_RANGE").number().to_bits(),
    SWARM_RANGE.to_bits()
  );
  assert_eq!(constants.field("GLOW_COLOR").text(), hex_text(GLOW_COLOR));
  assert_eq!(texts("GROWTH"), GROWTH);
  assert_eq!(
    texts("WING_COLORS"),
    WING_COLORS.into_iter().map(hex_text).collect::<Vec<_>>()
  );
}

#[test]
fn as_much_of_the_swarm_is_wanted_over_each_country_in_each_light() {
  Fixture::tracked("insects").check("insectsWanted", WANTED_CASES, |args| {
    insects_wanted(args[0].text(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn the_swarm_keeps_to_its_ground_and_changes_with_the_light_the_same() {
  let world = MadeUpWorld::read();

  Fixture::tracked("insects").check_close("walks", WALKS, |args| played(&world, args));
}

#[test]
fn the_swarm_copes_with_frames_no_walk_holds_the_same() {
  let world = MadeUpWorld::read();

  Fixture::tracked("insects").check_close("oddWalks", ODD_RUNS, |args| played(&world, args));
}
