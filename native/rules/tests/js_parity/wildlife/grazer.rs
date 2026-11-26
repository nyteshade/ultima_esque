//! `rules::wildlife` grazer gait against `renderer/wildlife/grazer-gait.js`.
//!
//! A swinging leg is a sine, so `legSwing` and `grazerLeg` are compared within the one
//! tolerance of `Fixture::check_close`. The neck and the mule's plod are plain arithmetic
//! and are held bit for bit.

use fixture_support::Fixture;
use rules::wildlife::{
  GRAZER_LEGS, LEG_BEATS, LYING_FOLD, MULE_NECK, WALK_SWING, grazer_leg, grazer_neck, leg_swing,
  mule_swing,
};

/// Cases in the `legSwing` group of `grazer.json`, as the generator reports them.
const LEG_SWING_CASES: usize = 199;
/// Cases in the `grazerLeg` group.
const GRAZER_LEG_CASES: usize = 542;
/// Cases in the `grazerNeck` group.
const GRAZER_NECK_CASES: usize = 1053;
/// Cases in the `muleSwing` group.
const MULE_SWING_CASES: usize = 98;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("grazer").group_names(),
    ["grazerLeg", "grazerNeck", "legSwing", "muleSwing"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("grazer").extra("constants");

  assert_eq!(
    usize::try_from(constants.field("GRAZER_LEGS").count()).unwrap(),
    GRAZER_LEGS
  );

  let beats = constants.field("LEG_BEATS").list();

  assert_eq!(beats.len(), LEG_BEATS.len());

  for (theirs, ours) in beats.iter().zip(LEG_BEATS) {
    assert_eq!(theirs.number().to_bits(), ours.to_bits());
  }

  for (name, value) in [
    ("WALK_SWING", WALK_SWING),
    ("LYING_FOLD", LYING_FOLD),
    ("MULE_NECK", MULE_NECK),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn a_leg_swings_the_same_in_a_stride() {
  Fixture::tracked("grazer").check_close("legSwing", LEG_SWING_CASES, |args| {
    leg_swing(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn a_grazer_holds_each_leg_the_same_walking_and_lying() {
  Fixture::tracked("grazer").check_close("grazerLeg", GRAZER_LEG_CASES, |args| {
    grazer_leg(
      args[0].number(),
      args[1].boolean(),
      args[2].number(),
      args[3].number(),
    )
    .into()
  });
}

#[test]
fn a_grazer_lowers_and_raises_its_neck_the_same() {
  Fixture::tracked("grazer").check("grazerNeck", GRAZER_NECK_CASES, |args| {
    grazer_neck(
      args[0].number(),
      args[1].boolean(),
      args[2].number(),
      args[3].number(),
    )
    .into()
  });
}

#[test]
fn a_mule_plods_the_same_for_each_pull_of_its_lead() {
  Fixture::tracked("grazer").check("muleSwing", MULE_SWING_CASES, |args| {
    mule_swing(args[0].number()).into()
  });
}
