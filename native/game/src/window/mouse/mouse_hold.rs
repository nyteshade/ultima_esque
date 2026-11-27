//! Who has the mouse: the game, which hides the cursor and turns the camera with it, or the
//! desktop.
//!
//! The rule, with no window in it so that it is tested without one:
//!
//! - The game holds the mouse only while its window has the keyboard. A cursor kept still
//!   and hidden while another window is in front would send the next click to that window.
//! - Focus gained takes the mouse; focus lost lets it go.
//! - The first Escape lets it go and leaves the run going; Escape again quits; a click in
//!   the window takes it back. Coming back to the window by the keyboard after an Escape
//!   does not take it: the player let go on purpose, and only a click says otherwise.
//! - A click in the window is always used up here. While the mouse is held it does nothing
//!   yet, which is said once.
//! - A run with nobody at the mouse (a bench route in the window) never takes it, and
//!   Escape quits at once.
//!
//! The browser version has no such rule to mirror: `renderer/input.js` never locks the
//! pointer (the camera turns only while a button is dragged), and Escape is bound to
//! nothing there, so the page stays open.

use super::mouse_action::MouseAction;
use super::mouse_cue::MouseCue;

/// Where the mouse is, as far as the game is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Holder {
  /// The desktop has it, and the game takes it when its window next has the keyboard.
  Desktop,
  /// The game has it: the cursor is hidden and the mouse turns the camera.
  Game,
  /// The desktop has it because the player pressed Escape; only a click takes it back.
  Paused,
}

/// Decides what the window does with the mouse on each [`MouseCue`], and remembers who has
/// it. Safe to feed any cue in any order: a repeated or out-of-turn cue asks for nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MouseHold {
  /// True when somebody is at the mouse: the player. False for a route followed by itself.
  played: bool,
  /// True while the window has the keyboard and mouse.
  focused: bool,
  /// Who has the mouse.
  holder: Holder,
  /// True once it has been said that the buttons do nothing yet.
  said_unbound: bool,
  /// True once it has been said that this platform cannot keep the cursor in the window.
  said_cannot_grab: bool,
}

impl MouseHold {
  /// The state before the window has the keyboard: the desktop has the mouse. `played` is
  /// true when a player is at the mouse and false when a route is followed by itself.
  #[must_use]
  pub fn new(played: bool) -> Self {
    Self {
      played,
      focused: false,
      holder: Holder::Desktop,
      said_unbound: false,
      said_cannot_grab: false,
    }
  }

  /// Takes in what happened and gives what the window must do about it.
  pub fn cue(&mut self, cue: MouseCue) -> MouseAction {
    if !self.played {
      return match cue {
        MouseCue::Escape => MouseAction::Quit,
        MouseCue::FocusGained | MouseCue::FocusLost | MouseCue::Click => MouseAction::Nothing,
      };
    }

    match (cue, self.holder) {
      (MouseCue::FocusGained, holder) => {
        self.focused = true;

        match holder {
          Holder::Desktop => self.take(),
          Holder::Game | Holder::Paused => MouseAction::Nothing,
        }
      }
      (MouseCue::FocusLost, holder) => {
        self.focused = false;

        match holder {
          Holder::Game => {
            self.holder = Holder::Desktop;

            MouseAction::Free
          }
          Holder::Desktop | Holder::Paused => MouseAction::Nothing,
        }
      }
      (MouseCue::Click, Holder::Game) => {
        if self.said_unbound {
          MouseAction::Nothing
        } else {
          self.said_unbound = true;

          MouseAction::SayUnbound
        }
      }
      (MouseCue::Click, Holder::Desktop | Holder::Paused) => {
        if self.focused {
          self.take()
        } else {
          // The click that brings a window forward can arrive before the news that it has
          // the keyboard. The pause is over; the focus that follows takes the mouse.
          self.holder = Holder::Desktop;

          MouseAction::Nothing
        }
      }
      (MouseCue::Escape, Holder::Game) => {
        self.holder = Holder::Paused;

        MouseAction::Pause
      }
      // The mouse is already free, so there is nothing left for Escape to let go of.
      (MouseCue::Escape, Holder::Desktop | Holder::Paused) => MouseAction::Quit,
    }
  }

  /// True while the game has the mouse, so that its movement turns the camera. While this
  /// is false the mouse is the desktop's and moving it must move nothing in the game.
  #[must_use]
  pub fn held(&self) -> bool {
    self.holder == Holder::Game
  }

  /// True from an Escape that let the mouse go until the click that takes it back.
  #[must_use]
  pub fn paused(&self) -> bool {
    self.holder == Holder::Paused
  }

  /// Notes how a [`MouseAction::Take`] went on this platform, and gives whether to say so.
  /// A platform that `could` keep the cursor in the window is reported every time; one that
  /// could not is reported once, and the game holds the mouse all the same: raw mouse
  /// movement still arrives, only the cursor stays visible and can leave the window.
  pub fn took(&mut self, could: bool) -> bool {
    if could {
      return true;
    }

    !std::mem::replace(&mut self.said_cannot_grab, true)
  }

  /// The game now has the mouse.
  fn take(&mut self) -> MouseAction {
    self.holder = Holder::Game;

    MouseAction::Take
  }
}
