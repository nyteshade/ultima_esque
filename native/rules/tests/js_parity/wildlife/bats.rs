//! `rules::wildlife` bats against `renderer/wildlife/bat-colony.js`.
//!
//! A bat's place is sines and cosines of its own time, so every group is compared within
//! the one tolerance of `Fixture::check_close`.
//!
//! A bat's heading is the arctangent of the step it took, the difference of two places
//! that each agree with JavaScript's only within that tolerance; a step is far shorter
//! than a place is far, so the heading can differ by much more. It is therefore held two
//! other ways: `facing` to the steps the JavaScript bats took (`headings`), and every
//! frame of every run here to `facing` of the step the Rust bat took, bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::facing::{facing, step_across};
use rules::wildlife::{BAT_COLOR, BAT_COUNT, BatColony};

/// Scripted evenings in the `evenings` group of `bats.json`.
const EVENINGS: usize = 3;
/// One-frame runs in the `edges` group, one for each share the bats may be out.
const EDGES: usize = 9;
/// Scripted runs in the `oddEvenings` group.
const ODD_RUNS: usize = 1;
/// Cases in the `headings` group, as the generator reports them.
const HEADINGS: usize = 426;

/// Plays the frames of a fixture case and gives every bat as `[visible, x, y, z, wing]`
/// after each, requiring on the way that each bat out faces the way it went and each
/// that is not keeps the heading it had.
fn played(args: &[JsValue]) -> JsValue {
  // How far the fixture's map runs before it repeats, east and south, in meters.
  let map = [args[1].list()[0].number(), args[1].list()[1].number()];
  let mut colony = BatColony::new(map);
  let mut before = [(0.0, 0.0, 0.0); BAT_COUNT];

  args[0]
    .list()
    .iter()
    .map(|frame| {
      let frame = frame.list();
      let around = [frame[1].number(), frame[2].number(), frame[3].number()];

      let bats = colony.step(frame[0].number(), around, frame[4].number());

      for (bat, (x, z, heading)) in bats.iter().zip(&mut before) {
        let faces = if bat.visible {
          facing(
            step_across(bat.x, *x, map[0]),
            step_across(bat.z, *z, map[1]),
          )
        } else {
          *heading
        };

        assert_eq!(bat.heading.to_bits(), faces.to_bits());
        (*x, *z, *heading) = (bat.x, bat.z, bat.heading);
      }

      bats
        .into_iter()
        .map(|bat| {
          std::iter::once(JsValue::from(bat.visible))
            .chain([bat.x, bat.y, bat.z, bat.wing].map(JsValue::from))
            .collect()
        })
        .collect::<JsValue>()
    })
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("bats").group_names(),
    ["edges", "evenings", "headings", "oddEvenings"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("bats").extra("constants");

  assert_eq!(
    usize::try_from(constants.field("BAT_COUNT").count()).unwrap(),
    BAT_COUNT
  );
  assert_eq!(constants.field("BAT_COLOR").text(), hex_text(BAT_COLOR));
}

#[test]
fn bats_flit_round_the_avatar_and_come_and_go_the_same() {
  Fixture::tracked("bats").check_close("evenings", EVENINGS, played);
}

#[test]
fn bats_show_from_the_same_share_of_the_dark() {
  Fixture::tracked("bats").check_close("edges", EDGES, played);
}

#[test]
fn bats_cope_with_frames_no_evening_holds_the_same() {
  Fixture::tracked("bats").check_close("oddEvenings", ODD_RUNS, played);
}

#[test]
fn a_bat_faces_the_way_each_step_took_it() {
  Fixture::tracked("bats").check_close("headings", HEADINGS, |args| {
    facing(args[0].number(), args[1].number()).into()
  });
}
