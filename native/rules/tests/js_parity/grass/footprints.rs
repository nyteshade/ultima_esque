//! `rules::footprints` against `renderer/footprint-trail.js`.
//!
//! A print's turn is an arctangent, and some turns show the last place in which the
//! platform's arctangent differs from V8's (measured with Node 26.12 on macOS arm64): in
//! the wandering walks, and since a print is left a whole stride on from the last, on the
//! diagonals of the edge calls and of the long trail too. So every group is compared
//! within the one tolerance of `Fixture::check_close`; which calls leave a print, under
//! which foot and in which place of the list are still compared exactly.

use super::plane::whole;
use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::footprints::{
  FOOT_APART, FootprintTrail, NOT_A_STEP, PRINT_ACROSS, PRINT_ALONG, PRINT_COLOR, PRINT_DISC,
  PRINT_DISC_SIDES, PRINT_LIFT, PRINT_OPACITY, PRINTS, SOFT, STRIDE,
};

/// Scripted walks in the `walks` group of `footprints.json`.
const WALKS: usize = 4;

/// Plays the calls of a fixture case through a new trail and gives what each left: a
/// print as `[slot, x, z, turn, count]`, or `null`.
fn played(args: &[JsValue]) -> JsValue {
  let map = args[1].list();
  let mut trail = FootprintTrail::new([map[0].number(), map[1].number()]);

  args[0]
    .list()
    .iter()
    .map(|call| {
      let call = call.list();

      trail
        .step(
          call[0].number(),
          call[1].number(),
          call[2].text(),
          call[3].boolean(),
        )
        .map_or(JsValue::Null, |print| {
          [
            whole(print.slot),
            print.x.into(),
            print.z.into(),
            print.turn.into(),
            whole(print.count),
          ]
          .into_iter()
          .collect()
        })
    })
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("footprints").group_names(),
    ["edges", "longTrail", "walks"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("footprints").extra("constants");
  let soft: Vec<&str> = constants
    .field("SOFT")
    .list()
    .iter()
    .map(JsValue::text)
    .collect();

  assert_eq!(soft, SOFT);
  assert_eq!(
    usize::try_from(constants.field("PRINTS").count()).unwrap(),
    PRINTS
  );
  assert_eq!(
    constants.field("PRINT_DISC_SIDES").count(),
    PRINT_DISC_SIDES
  );
  assert_eq!(constants.field("PRINT_COLOR").text(), hex_text(PRINT_COLOR));

  for (name, value) in [
    ("STRIDE", STRIDE),
    ("NOT_A_STEP", NOT_A_STEP),
    ("FOOT_APART", FOOT_APART),
    ("PRINT_LIFT", PRINT_LIFT),
    ("PRINT_DISC", PRINT_DISC),
    ("PRINT_ACROSS", PRINT_ACROSS),
    ("PRINT_ALONG", PRINT_ALONG),
    ("PRINT_OPACITY", PRINT_OPACITY),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn a_wandering_walk_leaves_the_same_prints_under_the_same_feet() {
  Fixture::tracked("footprints").check_close("walks", WALKS, played);
}

#[test]
fn a_stride_a_jump_and_a_place_that_is_nowhere_fall_on_the_same_side_of_each_line() {
  Fixture::tracked("footprints").check_close("edges", 1, played);
}

#[test]
fn a_long_trail_fills_every_print_and_starts_over_the_oldest() {
  Fixture::tracked("footprints").check_close("longTrail", 1, played);
}
