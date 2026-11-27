//! How the inside of a building is lit: three.js's point-light falloff and the light all
//! round a room, carried from `buildPlan` in renderer/interiors/build-plan.js. No fixture
//! holds these (the browser sets them up inside a function that needs a page), so the
//! figures three.js would give are worked out here from its own formula.

use rules::color::srgb_to_linear;
use rules::interiors::room_light::{
  FLAME_DECAY, FLAME_REACH, NEAREST_FALLOFF, ROOM_AMBIENT, ROOM_HEMISPHERE, falloff, room_around,
};

#[test]
fn a_point_light_falls_off_as_threes_does_and_is_gone_at_its_reach() {
  // getDistanceAttenuation: 1 / max(d^decay, 0.01) * saturate(1 - (d / reach)^4)^2.
  for distance in [0.5, 1.0, 2.0, 5.0, 10.0, 21.0] {
    let share = distance / FLAME_REACH;
    let soft = (1.0 - share * share * share * share).clamp(0.0, 1.0);
    let three = soft * soft / f64::max(distance.powf(FLAME_DECAY), NEAREST_FALLOFF);

    assert!((falloff(distance, FLAME_REACH, FLAME_DECAY) - three).abs() <= three * 1e-12);
  }

  assert_eq!(falloff(FLAME_REACH, FLAME_REACH, FLAME_DECAY), 0.0);
  assert_eq!(falloff(FLAME_REACH * 2.0, FLAME_REACH, FLAME_DECAY), 0.0);
  // At the light itself the strength is capped, not infinite.
  assert_eq!(
    falloff(0.0, FLAME_REACH, FLAME_DECAY),
    1.0 / NEAREST_FALLOFF
  );
}

#[test]
fn the_light_round_a_room_is_its_ambient_and_its_hemisphere_summed() {
  let (ambient, ambient_strength) = ROOM_AMBIENT;
  let (sky, ground, strength) = ROOM_HEMISPHERE;
  let [a, s, g] = [ambient, sky, ground].map(srgb_to_linear);
  let up = room_around(1.0);
  let down = room_around(-1.0);
  let level = room_around(0.0);

  for channel in 0..3 {
    let ambient = a[channel] * ambient_strength;

    assert!((up[channel] - (ambient + s[channel] * strength)).abs() < 1e-12);
    assert!((down[channel] - (ambient + g[channel] * strength)).abs() < 1e-12);
    assert!((level[channel] - (up[channel] + down[channel]) / 2.0).abs() < 1e-12);
  }
}

#[test]
fn a_pane_seen_from_inside_is_the_browsers_room_pane_by_day_and_by_night() {
  use rules::color::hex_text;
  use rules::interiors::place_light::{ROOM_PANE_DAY, ROOM_PANE_NIGHT};
  use rules::interiors::room_light::{ROOM_PANE_DAY_BYTES, ROOM_PANE_NIGHT_BYTES, room_pane};

  assert_eq!(hex_text(ROOM_PANE_DAY_BYTES), ROOM_PANE_DAY);
  assert_eq!(hex_text(ROOM_PANE_NIGHT_BYTES), ROOM_PANE_NIGHT);
  assert_eq!(room_pane(1.0), srgb_to_linear(ROOM_PANE_DAY_BYTES));
  assert_eq!(room_pane(0.0), srgb_to_linear(ROOM_PANE_NIGHT_BYTES));
}
