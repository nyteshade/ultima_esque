//! `rules::ripple_rings` against `renderer/ripple-rings.js`.

use fixture_support::{Fixture, JsValue};
use rules::{
  RING_BAND, RING_COUNT, RING_LIFE, RING_LIFT, RING_SIDES, RippleRings, ring_glow, ring_radius,
};

/// Cases in the `ringRadius` group of `ripple-rings.json`, as `npm run fixtures` reports
/// them.
const RING_RADIUS_CASES: usize = 163;
/// Cases in the `ringGlow` group.
const RING_GLOW_CASES: usize = 107;
/// Scripted runs in the `rings` group.
const RUNS: usize = 3;
/// Scripted runs in the `everyRing` group.
const EVERY_RING_RUNS: usize = 1;

/// Plays a scripted run of the fixture and gives what shows after each recorded frame:
/// with `every_ring`, every ring as `[x, z, radius, glow]`; without, those still glowing
/// as `[index, x, z, radius, glow]`.
fn played(args: &[JsValue], every_ring: bool) -> JsValue {
  let record_every = usize::try_from(args[1].count()).unwrap();
  let map = args[2].list();
  let map_meters = [map[0].number(), map[1].number()];
  let mut rings = RippleRings::new();
  let mut recorded = Vec::new();

  for (frame, step) in args[0].list().iter().enumerate() {
    let step = step.list();

    for start in step[1].list() {
      let start = start.list();

      rings.emit(start[0].number(), start[1].number(), start[2].number());
    }

    rings.update_near(
      step[0].number(),
      [step[2].number(), step[3].number()],
      map_meters,
    );

    if frame % record_every == 0 {
      recorded.push(
        rings
          .shown()
          .enumerate()
          .filter(|(_, ring)| every_ring || ring.glow > 0.0)
          .map(|(index, ring)| {
            let index = f64::from(u32::try_from(index).unwrap());
            let shown = [ring.x, ring.z, ring.radius, ring.glow];

            (!every_ring)
              .then_some(index)
              .into_iter()
              .chain(shown)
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
    Fixture::tracked("ripple-rings").group_names(),
    ["everyRing", "ringGlow", "ringRadius", "rings"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("ripple-rings").extra("constants");

  assert_eq!(
    usize::try_from(constants.field("RING_COUNT").count()).unwrap(),
    RING_COUNT
  );
  assert_eq!(constants.field("RING_SIDES").count(), RING_SIDES);

  for (name, value) in [
    ("RING_LIFE", RING_LIFE),
    ("RING_LIFT", RING_LIFT),
    ("RING_BAND", RING_BAND),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn a_ring_grows_as_ring_radius_says() {
  Fixture::tracked("ripple-rings").check("ringRadius", RING_RADIUS_CASES, |args| {
    ring_radius(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn a_ring_fades_as_ring_glow_says() {
  // Compared within the one tolerance: the fade is a power.
  Fixture::tracked("ripple-rings").check_close("ringGlow", RING_GLOW_CASES, |args| {
    ring_glow(args[0].number()).into()
  });
}

#[test]
fn rings_start_spread_fade_and_give_way_to_new_ones_the_same() {
  // Compared within the one tolerance: the fade is a power.
  Fixture::tracked("ripple-rings").check_close("rings", RUNS, |args| played(args, false));
}

#[test]
fn a_ring_that_has_faded_out_stays_as_it_was_when_it_went() {
  Fixture::tracked("ripple-rings")
    .check_close("everyRing", EVERY_RING_RUNS, |args| played(args, true));
}
