//! `rules::bubble_stream` against `renderer/bubble-stream.js`.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::water_surface::Sea;
use rules::{BUBBLE_COLOR, BUBBLE_COUNT, BUBBLE_OPACITY, BUBBLE_ROUGHNESS, BubbleStream};
use world::rng::Mulberry32;

/// Scripted dives in the `dives` group of `bubble-stream.json`.
const DIVES: usize = 5;
/// Scripted dives in the `everyBubble` group.
const EVERY_BUBBLE_DIVES: usize = 1;

/// Plays a scripted dive of the fixture and gives what shows after each frame: with
/// `every_bubble`, every bubble as `[x, y, z, radius]`; without, those in the water as
/// `[index, x, y, z, radius]`.
fn played(args: &[JsValue], every_bubble: bool) -> JsValue {
  let mut stream = BubbleStream::new(args[0].number());
  let mut generator = Mulberry32::new(args[1].count());
  let mut random = || generator.next_f64();
  // The sea the dive is under: its clock starts at 0 and runs on by each frame's length
  // before the frame.
  let mut sea = Sea {
    seconds: 0.0,
    tide_meters: args[3].number(),
    width_of_map: args[4].number(),
    depth_of_map: args[5].number(),
  };

  args[2]
    .list()
    .iter()
    .map(|step| {
      let step = step.list();
      let head = [step[1].number(), step[2].number(), step[3].number()];

      sea.seconds += step[0].number();

      stream
        .step(step[0].number(), head, step[4].boolean(), &sea, &mut random)
        .into_iter()
        .enumerate()
        .filter(|(_, bubble)| every_bubble || bubble.radius > 0.0)
        .map(|(index, bubble)| {
          let index = f64::from(u32::try_from(index).unwrap());
          let shown = [bubble.x, bubble.y, bubble.z, bubble.radius];

          (!every_bubble)
            .then_some(index)
            .into_iter()
            .chain(shown)
            .map(JsValue::from)
            .collect()
        })
        .collect::<JsValue>()
    })
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("bubble-stream").group_names(),
    ["dives", "everyBubble"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("bubble-stream").extra("constants");

  assert_eq!(
    usize::try_from(constants.field("BUBBLE_COUNT").count()).unwrap(),
    BUBBLE_COUNT
  );
  assert_eq!(
    constants.field("BUBBLE_COLOR").text(),
    hex_text(BUBBLE_COLOR)
  );
  assert_eq!(
    BUBBLE_ROUGHNESS.to_bits(),
    constants.field("BUBBLE_ROUGHNESS").number().to_bits()
  );
  assert_eq!(
    BUBBLE_OPACITY.to_bits(),
    constants.field("BUBBLE_OPACITY").number().to_bits()
  );
}

#[test]
fn bubbles_leave_rise_wobble_and_burst_at_the_surface_the_same() {
  // Compared within the one tolerance: the wobble is a sine and a cosine.
  Fixture::tracked("bubble-stream").check_close("dives", DIVES, |args| played(args, false));
}

#[test]
fn a_bubble_not_yet_breathed_out_waits_above_the_surface_and_does_not_rise() {
  Fixture::tracked("bubble-stream")
    .check_close("everyBubble", EVERY_BUBBLE_DIVES, |args| played(args, true));
}
