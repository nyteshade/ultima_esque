//! `rules::shore` against `renderer/terrain/shore.js`.

use fixture_support::{Fixture, JsValue};
use rules::shore::{
  CAUSTIC_DEPTHS, CAUSTIC_DRIFT, CAUSTIC_LINE, CAUSTIC_SHALLOWS, CAUSTIC_SPANS, CAUSTIC_STRENGTH,
  CAUSTIC_WAYS, DAMP_RANGE, DAMP_STRENGTH, DETAIL_TILE, FOAM_BREAKS_GAIN, FOAM_BREAKS_MEAN,
  FOAM_BREAKS_REPEAT, FOAM_COLOR, FOAM_EDGE, FOAM_SHOWS, FOAM_STRENGTH, GROUND_ROUGHNESS,
  LAP_ALONG, LAP_MEAN, LAP_RATE, LAP_REACH, caustic_spans, foam_at, foam_breaks_span, foam_heights,
  lap_wave,
};
use rules::textures::GROUND_DETAIL_BASE;

/// How far Meridian runs before it wraps, in meters: 512 tiles of 10 m.
const MERIDIAN_METERS: f64 = 5120.0;

/// How closely the fitted size of the foam's breaks must agree with the size the
/// JavaScript draws them at on Meridian, as a share of that size: a few of the last
/// places of a double, since one is a product and a quotient and the other a quotient.
const FITTING_TOLERANCE: f64 = 1e-14;

/// Cases in the `lapWave` group of `shore.json`, as `npm run fixtures` reports them.
const LAP_WAVE_CASES: usize = 4;
/// Cases in the `causticSpans` group.
const CAUSTIC_SPANS_CASES: usize = 8;
/// Cases in the `foamAt` group.
const FOAM_AT_CASES: usize = 610;

/// A list of numbers as the JavaScript writes it.
fn list(numbers: &[f64]) -> JsValue {
  numbers.iter().copied().map(JsValue::from).collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("shore").group_names(),
    ["causticSpans", "foamAt", "lapWave"]
  );
}

#[test]
fn the_figures_the_shader_takes_are_the_javascript_ones() {
  let constants = Fixture::tracked("shore").extra("constants");
  let same = |value: &JsValue, expected: f64, name: &str| {
    assert_eq!(expected.to_bits(), value.number().to_bits(), "{name}");
  };
  let lap = constants.field("LAP");
  let breaks = constants.field("FOAM_BREAKS");
  let damp = constants.field("DAMP");

  same(lap.field("rate"), LAP_RATE, "LAP.rate");
  same(lap.field("east"), LAP_ALONG[0], "LAP.east");
  same(lap.field("south"), LAP_ALONG[1], "LAP.south");
  same(lap.field("reach"), LAP_REACH, "LAP.reach");
  same(lap.field("mean"), LAP_MEAN, "LAP.mean");
  same(
    breaks.field("repeat"),
    FOAM_BREAKS_REPEAT,
    "FOAM_BREAKS.repeat",
  );
  same(breaks.field("gain"), FOAM_BREAKS_GAIN, "FOAM_BREAKS.gain");
  same(breaks.field("mean"), FOAM_BREAKS_MEAN, "FOAM_BREAKS.mean");
  // The grain's own middle gray, in both languages, is the mean the foam breaks about.
  same(
    constants.field("GROUND_DETAIL_BASE"),
    FOAM_BREAKS_MEAN,
    "GROUND_DETAIL_BASE",
  );
  same(
    constants.field("GROUND_DETAIL_BASE"),
    GROUND_DETAIL_BASE,
    "GROUND_DETAIL_BASE",
  );
  same(constants.field("DETAIL_TILE"), DETAIL_TILE, "DETAIL_TILE");
  same(
    constants.field("GROUND_ROUGHNESS"),
    GROUND_ROUGHNESS,
    "GROUND_ROUGHNESS",
  );
  same(damp.field("from"), DAMP_RANGE[0], "DAMP.from");
  same(damp.field("to"), DAMP_RANGE[1], "DAMP.to");
  same(damp.field("strength"), DAMP_STRENGTH, "DAMP.strength");
  same(
    constants.field("FOAM_STRENGTH"),
    FOAM_STRENGTH,
    "FOAM_STRENGTH",
  );
  same(
    constants.field("CAUSTIC_DRIFT"),
    CAUSTIC_DRIFT,
    "CAUSTIC_DRIFT",
  );
  same(
    constants.field("CAUSTIC_LINE"),
    CAUSTIC_LINE,
    "CAUSTIC_LINE",
  );
  same(
    constants.field("CAUSTIC_STRENGTH"),
    CAUSTIC_STRENGTH,
    "CAUSTIC_STRENGTH",
  );
  assert!(constants.field("FOAM_EDGE").same_as(&list(&FOAM_EDGE)));
  assert!(constants.field("FOAM_SHOWS").same_as(&list(&FOAM_SHOWS)));
  assert!(
    constants
      .field("FOAM_HEIGHTS")
      .same_as(&list(&foam_heights()))
  );
  assert!(constants.field("FOAM_COLOR").same_as(&list(&FOAM_COLOR)));
  assert!(
    constants
      .field("CAUSTIC_SPANS")
      .same_as(&list(&CAUSTIC_SPANS))
  );
  assert!(
    constants
      .field("CAUSTIC_SHALLOWS")
      .same_as(&list(&CAUSTIC_SHALLOWS))
  );
  assert!(
    constants
      .field("CAUSTIC_DEPTHS")
      .same_as(&list(&CAUSTIC_DEPTHS))
  );
  assert!(
    constants
      .field("CAUSTIC_WAYS")
      .same_as(&CAUSTIC_WAYS.iter().map(|way| list(way)).collect())
  );
}

#[test]
fn the_lapping_and_the_seabeds_light_fit_the_map_the_same() {
  let fixture = Fixture::tracked("shore");

  fixture.check("lapWave", LAP_WAVE_CASES, |args| {
    let [east, south] = lap_wave(args[0].number(), args[1].number());

    JsValue::object([("east", east.into()), ("south", south.into())])
  });
  fixture.check("causticSpans", CAUSTIC_SPANS_CASES, |args| {
    list(&caustic_spans(args[0].number()))
  });
}

#[test]
fn foam_lies_thins_and_breaks_up_the_beach_the_same() {
  Fixture::tracked("shore").check("foamAt", FOAM_AT_CASES, |args| {
    foam_at(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn foam_starts_at_the_waters_edge_and_is_gone_where_the_lap_has_run_to() {
  let grain = FOAM_BREAKS_MEAN;

  for lap in [LAP_MEAN - LAP_REACH, LAP_MEAN, LAP_MEAN + LAP_REACH] {
    assert!(lap > 0.0, "the lap always runs above the surface");
    // Whole where the water meets the sand, whatever the lap: no dry sand between the
    // water and its foam.
    assert_eq!(foam_at(0.0, lap, grain).to_bits(), 1.0_f64.to_bits());
    // Thinner the further up the beach, and none where the lap has run to or beyond.
    assert!(foam_at(lap * 0.6, lap, grain) < 1.0);
    assert!(foam_at(lap * 0.6, lap, grain) > 0.0);
    assert_eq!(foam_at(lap, lap, grain).to_bits(), 0.0_f64.to_bits());
    assert_eq!(foam_at(lap + 1.0, lap, grain).to_bits(), 0.0_f64.to_bits());
    // Under the water it is gone within the foam's edge.
    assert_eq!(
      foam_at(-FOAM_EDGE[1], lap, grain).to_bits(),
      0.0_f64.to_bits()
    );
    assert!(foam_at(-(FOAM_EDGE[0] + FOAM_EDGE[1]) / 2.0, lap, grain) > 0.0);
    // The grain tears it: half way up, a light grain keeps it and a dark one clears it.
    assert!(foam_at(lap * 0.5, lap, 1.0) > foam_at(lap * 0.5, lap, 0.72));
    assert_eq!(foam_at(lap * 0.5, lap, 0.72).to_bits(), 0.0_f64.to_bits());
  }
}

#[test]
fn the_foams_breaks_are_the_size_the_javascript_draws_them_on_meridian_and_fit_any_map() {
  // ground-material.js reads the grain at the chunk's texture coordinates times
  // FOAM_BREAKS.repeat: one repeat every DETAIL_TILE / FOAM_BREAKS.repeat meters.
  let drawn = DETAIL_TILE / FOAM_BREAKS_REPEAT;
  let fitted = foam_breaks_span(MERIDIAN_METERS);

  assert!(
    ((fitted - drawn) / drawn).abs() < FITTING_TOLERANCE,
    "{fitted} against {drawn}"
  );

  for map in [240.0_f64, 1000.5, 730.0, 81920.0, 3.0] {
    let repeats = map / foam_breaks_span(map);

    assert!(repeats >= 1.0, "{map}: {repeats}");
    assert!(
      (repeats - repeats.round()).abs() < FITTING_TOLERANCE * repeats,
      "{map}: {repeats} repeats"
    );
  }
}
