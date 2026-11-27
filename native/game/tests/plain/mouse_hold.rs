//! Who has the mouse, the game or the desktop: every cue from every state.

use game::{MouseAction, MouseCue, MouseHold};

/// A player's mouse after the window has been given the keyboard: the game holds it.
fn held() -> MouseHold {
  let mut mouse = MouseHold::new(true);

  assert_eq!(mouse.cue(MouseCue::FocusGained), MouseAction::Take);

  mouse
}

/// A player's mouse let go with Escape.
fn paused() -> MouseHold {
  let mut mouse = held();

  assert_eq!(mouse.cue(MouseCue::Escape), MouseAction::Pause);

  mouse
}

#[test]
fn the_mouse_is_not_taken_before_the_window_has_the_keyboard() {
  let mouse = MouseHold::new(true);

  assert!(
    !mouse.held(),
    "an opened window is not yet the one in front"
  );
  assert!(!mouse.paused());
}

#[test]
fn focus_gained_takes_the_mouse_and_a_second_report_of_it_asks_for_nothing() {
  let mut mouse = held();

  assert!(mouse.held());
  assert_eq!(mouse.cue(MouseCue::FocusGained), MouseAction::Nothing);
  assert!(mouse.held());
}

#[test]
fn focus_lost_lets_the_mouse_go_and_focus_gained_takes_it_back() {
  let mut mouse = held();

  assert_eq!(mouse.cue(MouseCue::FocusLost), MouseAction::Free);
  assert!(!mouse.held());
  assert!(!mouse.paused());
  assert_eq!(
    mouse.cue(MouseCue::FocusLost),
    MouseAction::Nothing,
    "it is let go once"
  );
  assert_eq!(mouse.cue(MouseCue::FocusGained), MouseAction::Take);
  assert!(mouse.held());
}

#[test]
fn a_click_while_the_mouse_is_held_is_used_up_and_said_to_do_nothing_only_once() {
  let mut mouse = held();

  assert_eq!(mouse.cue(MouseCue::Click), MouseAction::SayUnbound);
  assert_eq!(mouse.cue(MouseCue::Click), MouseAction::Nothing);
  assert_eq!(mouse.cue(MouseCue::Click), MouseAction::Nothing);
  assert!(mouse.held(), "a click never lets the mouse go or quits");
}

#[test]
fn the_first_escape_lets_the_mouse_go_and_the_second_quits() {
  let mut mouse = held();

  assert_eq!(mouse.cue(MouseCue::Escape), MouseAction::Pause);
  assert!(!mouse.held(), "the mouse turns nothing while paused");
  assert!(mouse.paused());
  assert_eq!(mouse.cue(MouseCue::Escape), MouseAction::Quit);
}

#[test]
fn a_click_while_paused_goes_on_without_quitting_and_escape_must_again_be_pressed_twice() {
  let mut mouse = paused();

  assert_eq!(mouse.cue(MouseCue::Click), MouseAction::Take);
  assert!(mouse.held());
  assert!(!mouse.paused());
  assert_eq!(mouse.cue(MouseCue::Escape), MouseAction::Pause);
  assert_eq!(mouse.cue(MouseCue::Escape), MouseAction::Quit);
}

#[test]
fn focus_coming_back_after_escape_does_not_take_the_mouse_until_a_click() {
  let mut mouse = paused();

  assert_eq!(
    mouse.cue(MouseCue::FocusLost),
    MouseAction::Nothing,
    "already let go"
  );
  assert!(mouse.paused());
  assert_eq!(mouse.cue(MouseCue::FocusGained), MouseAction::Nothing);
  assert!(!mouse.held());
  assert!(mouse.paused());
  assert_eq!(mouse.cue(MouseCue::Click), MouseAction::Take);
  assert!(mouse.held());
}

#[test]
fn a_click_that_arrives_before_its_focus_ends_the_pause_and_the_focus_takes_the_mouse() {
  let mut mouse = paused();

  assert_eq!(mouse.cue(MouseCue::FocusLost), MouseAction::Nothing);
  assert_eq!(
    mouse.cue(MouseCue::Click),
    MouseAction::Nothing,
    "no grab while another window has the keyboard"
  );
  assert!(!mouse.held());
  assert!(!mouse.paused());
  assert_eq!(mouse.cue(MouseCue::FocusGained), MouseAction::Take);
  assert!(mouse.held());
}

#[test]
fn a_click_on_a_window_behind_another_is_used_up_and_takes_nothing_until_focus() {
  let mut mouse = MouseHold::new(true);

  assert_eq!(mouse.cue(MouseCue::Click), MouseAction::Nothing);
  assert!(!mouse.held());
  assert_eq!(mouse.cue(MouseCue::FocusGained), MouseAction::Take);
}

#[test]
fn escape_with_the_mouse_already_free_quits() {
  let mut never_focused = MouseHold::new(true);

  assert_eq!(never_focused.cue(MouseCue::Escape), MouseAction::Quit);

  let mut behind = held();

  assert_eq!(behind.cue(MouseCue::FocusLost), MouseAction::Free);
  assert_eq!(behind.cue(MouseCue::Escape), MouseAction::Quit);
}

#[test]
fn a_route_followed_by_itself_never_takes_the_mouse_and_escape_quits_at_once() {
  let mut mouse = MouseHold::new(false);

  for cue in [
    MouseCue::FocusGained,
    MouseCue::Click,
    MouseCue::FocusLost,
    MouseCue::FocusGained,
  ] {
    assert_eq!(mouse.cue(cue), MouseAction::Nothing, "{cue:?}");
    assert!(!mouse.held());
  }

  assert_eq!(mouse.cue(MouseCue::Escape), MouseAction::Quit);
}

#[test]
fn a_platform_that_cannot_grab_still_runs_every_transition_and_says_so_once() {
  let mut mouse = MouseHold::new(true);

  assert_eq!(mouse.cue(MouseCue::FocusGained), MouseAction::Take);
  assert!(mouse.took(false), "the first failure is said");
  assert!(mouse.held(), "raw mouse movement still turns the camera");

  assert_eq!(mouse.cue(MouseCue::FocusLost), MouseAction::Free);
  assert_eq!(mouse.cue(MouseCue::FocusGained), MouseAction::Take);
  assert!(!mouse.took(false), "and not said again");
  assert!(mouse.held());

  assert_eq!(mouse.cue(MouseCue::Escape), MouseAction::Pause);
  assert!(!mouse.held());
  assert_eq!(mouse.cue(MouseCue::Click), MouseAction::Take);
  assert!(!mouse.took(false));
  assert_eq!(mouse.cue(MouseCue::Escape), MouseAction::Pause);
  assert_eq!(mouse.cue(MouseCue::Escape), MouseAction::Quit);
}

#[test]
fn a_platform_that_can_grab_is_reported_at_every_take() {
  let mut mouse = held();

  assert!(mouse.took(true));
  assert!(mouse.took(true));
}
