//! `rules::hud` against `renderer/hud-text.js`. Bit for bit: the readout's distances
//! are a hypotenuse, which the port takes by V8's own steps, and its figures are written
//! by `world::js_number::to_fixed`, which is held to JavaScript's `toFixed` in `world`.

use fixture_support::{Fixture, JsValue};
use rules::hud::{
  HudAvatar, HudLandmark, HudScene, HudText, WRITE_EVERY_MS, clock_text, mode_text,
};

/// Cases in the `clockText` group of `hud.json`.
const CLOCK_CASES: usize = 18;
/// Cases in the `modeText` group.
const MODE_CASES: usize = 8;
/// Scripted runs in the `runs` group.
const RUNS: usize = 5;

/// Plays a scripted run and gives, for each frame, what the readout wrote (or `null`)
/// and the smoothed frame time after it.
fn played(args: &[JsValue]) -> JsValue {
  let manifest = &args[0];
  let landmarks = manifest
    .field("landmarks")
    .list()
    .iter()
    .map(|landmark| HudLandmark {
      name: landmark.field("name").text().to_owned(),
      x: landmark.field("x").number(),
      y: landmark.field("y").number(),
    })
    .collect();
  let mut hud = HudText::new(
    manifest.field("widthTiles").number(),
    manifest.field("heightTiles").number(),
    landmarks,
    args[1].text(),
  );

  args[2]
    .list()
    .iter()
    .map(|step| {
      let step = step.list();
      let (avatar, scene) = (&step[1], &step[3]);
      let ground = scene.field("ground");
      let written = hud.update(
        step[0].number(),
        &HudAvatar {
          x: avatar.field("x").number(),
          y: avatar.field("y").number(),
          speed: avatar.field("speed").number(),
          flying: avatar.field("flying").boolean(),
          submerged: avatar.field("submerged").boolean(),
          swimming: avatar.field("swimming").boolean(),
          notice: avatar.field("notice").text(),
        },
        step[2].number(),
        &HudScene {
          prompt: scene.field("prompt").text(),
          indoors: scene.field("indoors").text(),
          weather: scene.field("weather").text(),
          hour: scene.field("hour").number(),
          ground: (!ground.is_missing()).then(|| ground.text()),
        },
        || step[4].text().to_owned(),
      );

      [
        written.map_or(JsValue::Null, |text| text.as_str().into()),
        hud.frame_ms().into(),
      ]
      .into_iter()
      .collect()
    })
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("hud").group_names(),
    ["clockText", "modeText", "runs"]
  );
}

#[test]
fn the_readout_is_rewritten_as_often() {
  let constants = Fixture::tracked("hud").extra("constants");

  assert_eq!(
    constants.field("WRITE_EVERY_MS").number().to_bits(),
    WRITE_EVERY_MS.to_bits()
  );
}

#[test]
fn the_clock_and_the_mode_read_the_same() {
  let fixture = Fixture::tracked("hud");

  fixture.check("clockText", CLOCK_CASES, |args| {
    clock_text(args[0].number()).as_str().into()
  });
  fixture.check("modeText", MODE_CASES, |args| {
    mode_text(args[0].boolean(), args[1].boolean(), args[2].boolean()).into()
  });
}

#[test]
fn the_readout_says_the_same_in_every_frame() {
  Fixture::tracked("hud").check("runs", RUNS, played);
}
