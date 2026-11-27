//! Keys turned into what the avatar and its camera do.

use game::{Command, HeldKeys, Key, KeyBindings};

#[test]
fn held_keys_are_an_intent_to_the_right_and_forward_and_opposites_cancel() {
  let mut held = HeldKeys::default();

  assert_eq!(held.intent(), (0.0, 0.0));

  held.set(Key::Forward, true);
  held.set(Key::Right, true);
  assert_eq!(held.intent(), (1.0, 1.0));

  held.set(Key::Back, true);
  held.set(Key::Left, true);
  assert_eq!(held.intent(), (0.0, 0.0), "opposite keys cancel");

  held.set(Key::Forward, false);
  held.set(Key::Right, false);
  assert_eq!(held.intent(), (-1.0, -1.0));
}

#[test]
fn shift_runs_c_dives_and_space_rises() {
  let mut held = HeldKeys::default();

  assert!(!held.running());
  assert_eq!(held.depth().to_bits(), 0.0_f64.to_bits());

  held.set(Key::Shift, true);
  held.set(Key::Dive, true);
  assert!(held.running());
  assert_eq!(held.depth().to_bits(), 1.0_f64.to_bits());

  held.set(Key::Space, true);
  assert_eq!(
    held.depth().to_bits(),
    0.0_f64.to_bits(),
    "dive and rise together cancel"
  );

  held.set(Key::Dive, false);
  assert_eq!(held.depth().to_bits(), (-1.0_f64).to_bits());
}

#[test]
fn keys_that_are_only_pressed_are_not_held_and_losing_the_keyboard_lets_go_of_all() {
  let mut held = HeldKeys::default();

  for key in [
    Key::Control,
    Key::ZoomNear,
    Key::ZoomMiddle,
    Key::ZoomFar,
    Key::FirstPerson,
    Key::FreeCamera,
    Key::HideText,
  ] {
    held.set(key, true);
  }

  assert_eq!(held, HeldKeys::default());

  held.set(Key::Forward, true);
  held.set(Key::Shift, true);
  held.release_all();
  assert_eq!(held, HeldKeys::default());
}

#[test]
fn one_two_and_three_are_the_near_middle_and_far_zoom() {
  let mut bindings = KeyBindings::default();

  assert_eq!(
    bindings.pressed(Key::ZoomNear, 0.0),
    Some(Command::Zoom(4.0))
  );
  assert_eq!(
    bindings.pressed(Key::ZoomMiddle, 0.0),
    Some(Command::Zoom(11.0))
  );
  assert_eq!(
    bindings.pressed(Key::ZoomFar, 0.0),
    Some(Command::Zoom(64.0))
  );
}

#[test]
fn space_twice_within_350_milliseconds_takes_off_and_once_does_not() {
  let mut bindings = KeyBindings::default();

  assert_eq!(
    bindings.pressed(Key::Space, 1000.0),
    None,
    "the first press of all"
  );
  assert_eq!(bindings.pressed(Key::Space, 1349.0), Some(Command::TakeOff));
  // A third press soon after is a second of its own pair, as in the browser version.
  assert_eq!(bindings.pressed(Key::Space, 1500.0), Some(Command::TakeOff));
  assert_eq!(
    bindings.pressed(Key::Space, 1850.0),
    None,
    "exactly 350 ms is too slow"
  );
  assert_eq!(bindings.pressed(Key::Space, 9000.0), None);
}

#[test]
fn ctrl_lands_f_changes_person_v_changes_camera_h_hides_text_and_movement_asks_nothing() {
  let mut bindings = KeyBindings::default();

  assert_eq!(bindings.pressed(Key::Control, 0.0), Some(Command::Land));
  assert_eq!(
    bindings.pressed(Key::FirstPerson, 0.0),
    Some(Command::ToggleFirstPerson)
  );
  assert_eq!(
    bindings.pressed(Key::FreeCamera, 0.0),
    Some(Command::ToggleFreeCamera)
  );
  assert_eq!(
    bindings.pressed(Key::HideText, 0.0),
    Some(Command::ToggleText)
  );

  for key in [
    Key::Forward,
    Key::Back,
    Key::Left,
    Key::Right,
    Key::Shift,
    Key::Dive,
  ] {
    assert_eq!(bindings.pressed(key, 0.0), None);
  }
}
