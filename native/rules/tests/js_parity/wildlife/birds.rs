//! `rules::wildlife` birds against `renderer/wildlife/bird-flock.js`.
//!
//! The flock's middle and each bird's weave are sines and cosines, so every group is
//! compared within the one tolerance of `Fixture::check_close`.
//!
//! A bird's heading is the arctangent of the step it took, the difference of two places
//! that each agree with JavaScript's only within that tolerance; a step is far shorter
//! than a place is far, so the heading can differ by much more. It is therefore held two
//! other ways: `facing` to the steps the JavaScript birds took (`headings`), and every
//! frame of every run here to `facing` of the step the Rust bird took, bit for bit, or
//! to the heading it had where it did not move. Whether each bird turned is compared
//! with JavaScript's as a flag.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::facing::{facing, step_across};
use rules::wildlife::{BirdFlock, FLOCK, GULL_COLOR, INLAND_COLOR};

/// Scripted days in the `days` group of `birds.json`.
const DAYS: usize = 3;
/// One-frame runs in the `shares` group, one for each share of the flock that may fly.
const SHARES: usize = 11;
/// Scripted runs in the `oddDays` group.
const ODD_RUNS: usize = 1;
/// Cases in the `headings` group, as the generator reports them.
const HEADINGS: usize = 1099;

/// A bird turns to face the way it went only if it moved further than this, squared, in
/// meters. Same value as `MOVED` in bird-flock.js and in `rules::wildlife`'s birds.
const MOVED: f64 = 1e-8;

/// Plays the frames of a fixture case and gives `[visible, shore, birds]` after each
/// recorded frame, every bird as `[visible, x, y, z, turned, flap]`, requiring on the way
/// that each bird that moved faces the way it went and each that did not keeps the
/// heading it had.
fn played(args: &[JsValue]) -> JsValue {
  let mut before = [(0.0, 0.0, 0.0, 0.0); FLOCK];
  let record_every = usize::try_from(args[1].count()).unwrap();
  // How far the fixture's map runs before it repeats, east and south, in meters.
  let map = [args[2].list()[0].number(), args[2].list()[1].number()];
  let mut flock = BirdFlock::new(map);
  let mut recorded = Vec::new();

  for (at, frame) in args[0].list().iter().enumerate() {
    let frame = frame.list();
    let camera = [frame[1].number(), frame[2].number(), frame[3].number()];
    let shown = flock.step(
      frame[0].number(),
      camera,
      frame[4].number(),
      frame[5].number(),
    );

    let mut turned = [false; FLOCK];

    for ((bird, (x, y, z, heading)), turned) in shown.birds.iter().zip(&mut before).zip(&mut turned)
    {
      let (east, up, south) = (
        step_across(bird.x, *x, map[0]),
        bird.y - *y,
        step_across(bird.z, *z, map[1]),
      );

      *turned = east * east + up * up + south * south > MOVED;

      let faces = if *turned {
        facing(east, south)
      } else {
        *heading
      };

      assert_eq!(bird.heading.to_bits(), faces.to_bits());
      (*x, *y, *z, *heading) = (bird.x, bird.y, bird.z, bird.heading);
    }

    if at % record_every == 0 {
      let birds: JsValue = shown
        .birds
        .into_iter()
        .zip(turned)
        .map(|(bird, turned)| {
          [
            bird.visible.into(),
            bird.x.into(),
            bird.y.into(),
            bird.z.into(),
            turned.into(),
            bird.flap.into(),
          ]
          .into_iter()
          .collect::<JsValue>()
        })
        .collect::<JsValue>();

      recorded.push(
        [shown.visible.into(), shown.shore.into(), birds]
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
    Fixture::tracked("birds").group_names(),
    ["days", "headings", "oddDays", "shares"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("birds").extra("constants");

  assert_eq!(
    usize::try_from(constants.field("FLOCK").count()).unwrap(),
    FLOCK
  );
  assert_eq!(
    constants.field("INLAND_COLOR").text(),
    hex_text(INLAND_COLOR)
  );
  assert_eq!(constants.field("GULL_COLOR").text(), hex_text(GULL_COLOR));
}

#[test]
fn the_flock_wheels_weaves_and_turns_to_gulls_the_same() {
  Fixture::tracked("birds").check_close("days", DAYS, played);
}

#[test]
fn as_many_birds_fly_at_each_share_of_the_flock() {
  Fixture::tracked("birds").check_close("shares", SHARES, played);
}

#[test]
fn the_flock_copes_with_frames_no_day_holds_the_same() {
  Fixture::tracked("birds").check_close("oddDays", ODD_RUNS, played);
}

#[test]
fn a_bird_faces_the_way_each_step_took_it() {
  Fixture::tracked("birds").check_close("headings", HEADINGS, |args| {
    facing(args[0].number(), args[1].number()).into()
  });
}
