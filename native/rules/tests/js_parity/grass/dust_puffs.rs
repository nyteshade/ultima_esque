//! `rules::dust_puffs` against `renderer/dust-rise.js`. Bit for bit: the rule only adds
//! and multiplies.

use super::plane::{plane, whole};
use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::dust_puffs::{
  DRY_ENOUGH, DUSTY, DustPuffs, FOOTFALL, PUFF_COUNT, PUFF_LIFE, PUFF_OPACITY, PUFF_ROUGHNESS,
  RUNNING, Runner,
};
use world::rng::Mulberry32;

/// Scripted runs in the `runs` group of `dust-puffs.json`.
const RUNS: usize = 5;

/// Plays a scripted run of the fixture and gives, for each recorded frame, its number,
/// the colour raised and the puffs: with `every_puff`, every puff as
/// `[x, y, z, radius, color]`;
/// without, those in the air with their number first. A frame is recorded every so many,
/// and whenever it raises a puff.
fn played(args: &[JsValue], every_puff: bool) -> JsValue {
  let mut generator = Mulberry32::new(args[0].count());
  let mut random = || generator.next_f64();
  let ground_at = plane(&args[1]);
  let downwind = args[2].list();
  let record_every = usize::try_from(args[3].count()).unwrap();
  let map = args[5].list();
  let mut dust = DustPuffs::new(
    [downwind[0].number(), downwind[1].number()],
    [map[0].number(), map[1].number()],
  );
  let mut recorded = Vec::new();

  for (frame, step) in args[4].list().iter().enumerate() {
    let step = step.list();
    let runner = Runner {
      place: [step[1].number(), step[2].number()],
      terrain: step[3].text(),
      speed: step[4].number(),
      dry: step[5].number(),
    };
    let now = dust.step(step[0].number(), runner, &ground_at, &mut random);

    if frame % record_every == 0 || now.raised.is_some() {
      let puffs: JsValue = now
        .puffs
        .into_iter()
        .enumerate()
        .filter(|(_, puff)| every_puff || puff.radius > 0.0)
        .map(|(index, puff)| {
          (!every_puff)
            .then(|| whole(index))
            .into_iter()
            .chain([puff.x, puff.y, puff.z, puff.radius].map(JsValue::from))
            .chain([puff.color.map_or(JsValue::Undefined, |color| {
              JsValue::from(hex_text(color).as_str())
            })])
            .collect()
        })
        .collect();
      let raised = now.raised.map_or(JsValue::Undefined, |color| {
        JsValue::from(hex_text(color).as_str())
      });

      recorded.push(
        [whole(frame), raised, puffs]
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
    Fixture::tracked("dust-puffs").group_names(),
    ["everyPuff", "runs"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("dust-puffs").extra("constants");
  let dusty = constants.field("DUSTY");

  assert_eq!(
    usize::try_from(constants.field("PUFF_COUNT").count()).unwrap(),
    PUFF_COUNT
  );

  for (terrain, color) in DUSTY {
    assert_eq!(dusty.field(terrain).text(), hex_text(color), "{terrain}");
  }

  for (name, value) in [
    ("RUNNING", RUNNING),
    ("PUFF_LIFE", PUFF_LIFE),
    ("DRY_ENOUGH", DRY_ENOUGH),
    ("FOOTFALL", FOOTFALL),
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
fn dust_rises_at_the_same_footfalls_and_swells_drifts_and_thins_the_same() {
  Fixture::tracked("dust-puffs").check("runs", RUNS, |args| played(args, false));
}

#[test]
fn a_puff_that_has_thinned_away_and_a_broken_clock_leave_the_same_behind() {
  Fixture::tracked("dust-puffs").check("everyPuff", 1, |args| played(args, true));
}
