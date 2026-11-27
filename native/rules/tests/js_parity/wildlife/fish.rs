//! `rules::wildlife` fish against `renderer/wildlife/fish-school.js`, over the seabed of
//! the made-up world.
//!
//! A fish's place is a sine and a cosine of its angle round the camera, so the dives are
//! compared within the one tolerance of `Fixture::check_close`. The sizes are plain
//! arithmetic on seeded draws and are held bit for bit.
//!
//! A fish's heading is the arctangent of the step it took, the difference of two places
//! that each agree with JavaScript's only within that tolerance; a step is far shorter
//! than a place is far, so the heading can differ by much more. It is therefore held two
//! other ways: `facing` to the steps the JavaScript fish took (`headings`), and every
//! frame of every dive here to `facing` of the step the Rust fish took, bit for bit.

use super::super::support::MadeUpWorld;
use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::facing::{facing, step_across};
use rules::wildlife::{FISH_COLORS, FishSchool, SCHOOL};
use world::js_number::round;

/// Scripted dives in the `dives` group of `fish.json`.
const DIVES: usize = 3;
/// Scripted runs in the `oddDives` group.
const ODD_RUNS: usize = 1;
/// Cases in the `headings` group, as the generator reports them.
const HEADINGS: usize = 748;

/// The seabed of the dives is read at places this many to the meter. A fish's place agrees
/// with JavaScript's only as closely as a sine and a cosine do, and the seabed under a
/// place a hair off can differ by a larger share of a small height than that; read on a
/// lattice, it is the same place for both. Same value as `SEABED_STEPS` in
/// fish.cases.mjs.
const SEABED_STEPS: f64 = 16.0;

/// Plays the frames of a fixture case over the made-up world's seabed and gives
/// `[visible, fish]` after each recorded frame, every fish as `[visible, x, y, z, tail]`,
/// requiring on the way that under water each fish faces the way it went and above it
/// keeps the heading it had.
fn played(world: &MadeUpWorld, args: &[JsValue]) -> JsValue {
  let sampler = world.sampler();
  let tile = world.manifest.tile_size_meters;
  // The seabed is read on the lattice fish.cases.mjs reads it on: see `SEABED_STEPS`.
  let stepped = |meters: f64| round(meters * SEABED_STEPS) / SEABED_STEPS;
  let floor_at = |x: f64, z: f64| sampler.height_at(stepped(x) / tile, stepped(z) / tile) * tile;
  let record_every = usize::try_from(args[1].count()).unwrap();
  // How far the fixture's map runs before it repeats, east and south, in meters.
  let map = [args[2].list()[0].number(), args[2].list()[1].number()];
  let mut school = FishSchool::new(map);
  let mut recorded = Vec::new();
  let mut before = [(0.0, 0.0, 0.0); SCHOOL];

  for (at, frame) in args[0].list().iter().enumerate() {
    let frame = frame.list();
    let shown = school.step(
      frame[0].number(),
      [frame[1].number(), frame[2].number()],
      frame[3].boolean(),
      floor_at,
    );

    for (fish, (x, z, heading)) in shown.fish.iter().zip(&mut before) {
      let faces = if shown.visible {
        facing(
          step_across(fish.x, *x, map[0]),
          step_across(fish.z, *z, map[1]),
        )
      } else {
        *heading
      };

      assert_eq!(fish.heading.to_bits(), faces.to_bits());
      (*x, *z, *heading) = (fish.x, fish.z, fish.heading);
    }

    if at % record_every == 0 {
      let fish: JsValue = shown
        .fish
        .into_iter()
        .map(|fish| {
          std::iter::once(JsValue::from(fish.visible))
            .chain([fish.x, fish.y, fish.z, fish.tail].map(JsValue::from))
            .collect()
        })
        .collect::<JsValue>();

      recorded.push(
        [shown.visible.into(), fish]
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
    Fixture::tracked("fish").group_names(),
    ["dives", "headings", "oddDives"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let fixture = Fixture::tracked("fish");
  let constants = fixture.extra("constants");
  let colors: Vec<String> = FISH_COLORS.into_iter().map(hex_text).collect();
  let listed: Vec<&str> = constants
    .field("FISH_COLORS")
    .list()
    .iter()
    .map(JsValue::text)
    .collect();

  assert_eq!(
    usize::try_from(constants.field("SCHOOL").count()).unwrap(),
    SCHOOL
  );
  assert_eq!(listed, colors);
}

#[test]
fn each_fish_is_the_same_size() {
  let sizes = Fixture::tracked("fish").extra("sizes");
  // On any map: the sizes do not come of it.
  let ours = FishSchool::new([240.0, 240.0]).sizes();

  assert_eq!(sizes.list().len(), SCHOOL);

  for (theirs, ours) in sizes.list().iter().zip(ours) {
    assert_eq!(theirs.number().to_bits(), ours.to_bits());
  }
}

#[test]
fn the_school_circles_the_camera_over_the_seabed_the_same() {
  let world = MadeUpWorld::read();

  Fixture::tracked("fish").check_close("dives", DIVES, |args| played(&world, args));
}

#[test]
fn the_school_copes_with_frames_no_dive_holds_the_same() {
  let world = MadeUpWorld::read();

  Fixture::tracked("fish").check_close("oddDives", ODD_RUNS, |args| played(&world, args));
}

#[test]
fn a_fish_faces_the_way_each_step_took_it() {
  Fixture::tracked("fish").check_close("headings", HEADINGS, |args| {
    facing(args[0].number(), args[1].number()).into()
  });
}
