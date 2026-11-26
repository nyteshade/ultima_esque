//! `rules::breath` against `renderer/breath-puffs.js`.
//!
//! A puff starts where the sine and cosine of the body's heading put it and drifts by
//! them, so the walks are compared within the one tolerance of `Fixture::check_close`.
//! `puffRadius` is plain arithmetic and is held bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::breath::{
  BreathPuffs, Breather, PUFF_COLOR, PUFF_COUNT, PUFF_LIFE, PUFF_OPACITY, PUFF_ROUGHNESS,
  puff_radius,
};
use rules::color::hex_text;

/// Cases in the `puffRadius` group of `breath.json`, as the generator reports them.
const PUFF_RADIUS_CASES: usize = 72;
/// Scripted walks in the `breaths` group.
const WALKS: usize = 4;
/// Scripted runs in the `oddBreaths` group.
const ODD_RUNS: usize = 1;

/// Plays the frames of a fixture case and gives every puff as `[x, y, z, radius]` after
/// each recorded frame.
fn played(args: &[JsValue]) -> JsValue {
  let record_every = usize::try_from(args[1].count()).unwrap();
  let map = args[2].list();
  let mut puffs = BreathPuffs::new([map[0].number(), map[1].number()]);
  let mut recorded = Vec::new();

  for (at, frame) in args[0].list().iter().enumerate() {
    let frame = frame.list();
    let shown = puffs.step(
      frame[0].number(),
      &Breather {
        mouth: [frame[1].number(), frame[2].number(), frame[3].number()],
        turn: frame[4].number(),
        cold: frame[5].boolean(),
        effort: frame[6].number(),
      },
    );

    if at % record_every == 0 {
      recorded.push(
        shown
          .into_iter()
          .map(|puff| {
            [puff.x, puff.y, puff.z, puff.radius]
              .into_iter()
              .map(JsValue::from)
              .collect()
          })
          .collect::<JsValue>(),
      );
    }
  }

  recorded.into_iter().collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("breath").group_names(),
    ["breaths", "oddBreaths", "puffRadius"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("breath").extra("constants");

  assert_eq!(
    usize::try_from(constants.field("PUFF_COUNT").count()).unwrap(),
    PUFF_COUNT
  );
  assert_eq!(constants.field("PUFF_COLOR").text(), hex_text(PUFF_COLOR));

  for (name, value) in [
    ("PUFF_LIFE", PUFF_LIFE),
    ("PUFF_ROUGHNESS", PUFF_ROUGHNESS),
    ("PUFF_OPACITY", PUFF_OPACITY),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn a_puff_swells_and_thins_as_puff_radius_says() {
  Fixture::tracked("breath").check("puffRadius", PUFF_RADIUS_CASES, |args| {
    puff_radius(args[0].number()).into()
  });
}

#[test]
fn breath_comes_drifts_and_thins_away_the_same() {
  Fixture::tracked("breath").check_close("breaths", WALKS, played);
}

#[test]
fn breath_copes_with_frames_no_walk_holds_the_same() {
  Fixture::tracked("breath").check_close("oddBreaths", ODD_RUNS, played);
}
