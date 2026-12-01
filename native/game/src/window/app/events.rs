//! The window program's answers to winit's events.

use std::sync::Arc;
use std::time::{Duration, Instant};

use rules::keys::{KeyAction, SKIP_HOURS, action_for};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, KeyEvent, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowId;

use super::app::App;
use super::frame::FrameOutcome;
use crate::window::controls::{Command, Key};
use crate::window::fly_controls::FlyKey;
use crate::window::mouse::MouseCue;
use crate::window::pilot::Pilot;
use crate::window::player_pilot::WHEEL_PIXELS_PER_LINE;
use crate::window::window_session::WindowSession;

/// How long to wait before asking the display again after it gave nothing to draw into, in
/// milliseconds. A hidden window is asked ten times a second: soon enough that coming back
/// into view looks instant, and seldom enough to cost nothing while hidden.
const HIDDEN_RETRY_MILLISECONDS: u64 = 100;

/// Milliseconds in a second, for the clock a double tap is told by.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// What a physical key means to the avatar and its camera, if anything. The same keys as
/// `renderer/input.js` and `renderer/keys.js` read by their `code`, and V.
fn key_of(code: KeyCode) -> Option<Key> {
  match code {
    KeyCode::KeyW | KeyCode::ArrowUp => Some(Key::Forward),
    KeyCode::KeyS | KeyCode::ArrowDown => Some(Key::Back),
    KeyCode::KeyA | KeyCode::ArrowLeft => Some(Key::Left),
    KeyCode::KeyD | KeyCode::ArrowRight => Some(Key::Right),
    KeyCode::ShiftLeft | KeyCode::ShiftRight => Some(Key::Shift),
    KeyCode::KeyC => Some(Key::Dive),
    KeyCode::Space => Some(Key::Space),
    KeyCode::ControlLeft | KeyCode::ControlRight => Some(Key::Control),
    KeyCode::Digit1 => Some(Key::ZoomNear),
    KeyCode::Digit2 => Some(Key::ZoomMiddle),
    KeyCode::Digit3 => Some(Key::ZoomFar),
    KeyCode::KeyF => Some(Key::FirstPerson),
    KeyCode::KeyV => Some(Key::FreeCamera),
    KeyCode::KeyH => Some(Key::HideText),
    KeyCode::KeyT => Some(Key::NextWeather),
    KeyCode::KeyG => Some(Key::SkipHours),
    KeyCode::KeyM => Some(Key::Mute),
    _ => None,
  }
}

/// The control of the free camera a physical key stands for, if any.
fn fly_key(code: KeyCode) -> Option<FlyKey> {
  match code {
    KeyCode::KeyW => Some(FlyKey::Forward),
    KeyCode::KeyS => Some(FlyKey::Back),
    KeyCode::KeyA => Some(FlyKey::Left),
    KeyCode::KeyD => Some(FlyKey::Right),
    KeyCode::Space => Some(FlyKey::Up),
    KeyCode::KeyC => Some(FlyKey::Down),
    KeyCode::ShiftLeft | KeyCode::ShiftRight => Some(FlyKey::Boost),
    _ => None,
  }
}

impl ApplicationHandler for App<'_> {
  /// Windows and surfaces are created here, not before the loop runs. On desktop this is
  /// called once at startup; on mobile, on every resume.
  fn resumed(&mut self, event_loop: &ActiveEventLoop) {
    if self.session.is_some() {
      return;
    }

    match WindowSession::open(
      event_loop,
      &self.options,
      Arc::clone(&self.world),
      self.land.clone(),
    ) {
      Ok(session) => {
        self.pilot.resize(session.surface.shape().aspect());
        session.window.request_redraw();
        self.session = Some(session);
        self.opened = Some(Instant::now());
        self.say_focus("window opened");
      }
      Err(error) => self.fail(event_loop, error),
    }
  }

  fn window_event(&mut self, event_loop: &ActiveEventLoop, _window: WindowId, event: WindowEvent) {
    // The window may now be on another monitor, or its monitor in another mode: the time a
    // frame has is read again.
    if matches!(
      event,
      WindowEvent::Moved(_) | WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }
    ) {
      self.read_budget();
    }

    let Some(session) = self.session.as_mut() else {
      return;
    };

    match event {
      WindowEvent::CloseRequested => event_loop.exit(),
      // The first Escape lets the mouse go, the second quits; held down, it is one press.
      WindowEvent::KeyboardInput {
        event:
          KeyEvent {
            physical_key: PhysicalKey::Code(KeyCode::Escape),
            state: ElementState::Pressed,
            repeat,
            ..
          },
        ..
      } => {
        if !repeat {
          self.mouse_cue(event_loop, MouseCue::Escape);
        }
      }
      WindowEvent::KeyboardInput {
        event:
          KeyEvent {
            physical_key: PhysicalKey::Code(code),
            state,
            repeat,
            ..
          },
        ..
      } => {
        // E speaks to whoever is near, as `use` in keys.js does out in the world; the
        // frame does it, which knows who is near.
        if state == ElementState::Pressed
          && !repeat
          && action_for(&format!("{code:?}")) == Some(KeyAction::Use)
        {
          self.speak = true;
        }

        if let Pilot::Player(player) = &mut self.pilot {
          let down = state == ElementState::Pressed;
          let now = self.started.elapsed().as_secs_f64() * MILLISECONDS_PER_SECOND;

          match player.key(key_of(code), fly_key(code), down, down && !repeat, now) {
            Ok(Some(Command::ToggleText)) => {
              session.hud.toggle();
              session.show_hud();
            }
            Ok(Some(Command::NextWeather)) => {
              if let Some(weather) = session.weather.as_mut() {
                weather.next();
                println!("weather: turning to {}", weather.name());
              }
            }
            Ok(Some(Command::SkipHours)) => {
              self.clock.skip(SKIP_HOURS);
              println!("clock: two hours on");
            }
            Ok(Some(Command::ToggleMute)) => self.sound.toggle_mute(),
            Ok(_) => {}
            Err(error) => self.fail(event_loop, error),
          }
        }
      }
      // A key let go while another window has the keyboard is never reported here.
      WindowEvent::Focused(false) => {
        if let Pilot::Player(player) = &mut self.pilot {
          player.release_all();
        }

        self.say_focus("focus lost");
        self.mouse_cue(event_loop, MouseCue::FocusLost);
      }
      WindowEvent::Focused(true) => {
        self.say_focus("focus gained");
        self.mouse_cue(event_loop, MouseCue::FocusGained);
      }
      // Every click in the window ends here, so none falls through to anything else. A
      // button coming up is used up too, and asks for nothing.
      WindowEvent::MouseInput { state, .. } => {
        if state == ElementState::Pressed {
          self.mouse_cue(event_loop, MouseCue::Click);
        }
      }
      WindowEvent::MouseWheel { delta, .. } => {
        if let Pilot::Player(player) = &mut self.pilot {
          // winit counts scrolling away from the player as positive; a browser's `deltaY`,
          // which the zoom is written for, counts it as negative.
          player.scrolled(match delta {
            MouseScrollDelta::LineDelta(_, lines) => -f64::from(lines) * WHEEL_PIXELS_PER_LINE,
            MouseScrollDelta::PixelDelta(pixels) => -pixels.y,
          });
        }
      }
      WindowEvent::Resized(size) => match session.resize(size) {
        Ok(()) => self.pilot.resize(session.surface.shape().aspect()),
        Err(error) => self.fail(event_loop, error),
      },
      WindowEvent::RedrawRequested => match self.frame() {
        // Ask for the next frame straight away: a continuous game loop.
        Ok(FrameOutcome::Shown) => {
          if let Some(session) = &self.session {
            session.window.request_redraw();
          }
        }
        // Asking again at once would spin a whole core for as long as the window is hidden,
        // so the loop sleeps a little first; `about_to_wait` asks again.
        Ok(FrameOutcome::Skipped) => {
          let retry_at = Instant::now() + Duration::from_millis(HIDDEN_RETRY_MILLISECONDS);

          self.retry_at = Some(retry_at);
          event_loop.set_control_flow(ControlFlow::WaitUntil(retry_at));
        }
        Ok(FrameOutcome::Finished) => event_loop.exit(),
        Err(error) => self.fail(event_loop, error),
      },
      _ => {}
    }
  }

  /// Raw input, not tied to a window. `MouseMotion` is unaccelerated mouse movement and keeps
  /// arriving while the cursor is locked, and also while the mouse is the desktop's (after
  /// Escape, or with another window in front), when it must turn nothing.
  fn device_event(&mut self, _event_loop: &ActiveEventLoop, _device: DeviceId, event: DeviceEvent) {
    if !self.mouse.held() {
      return;
    }

    if let (
      Pilot::Player(player),
      DeviceEvent::MouseMotion {
        delta: (right, down),
      },
    ) = (&mut self.pilot, event)
    {
      player.mouse_moved(right, down);
    }
  }

  fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
    let out_of_time = self
      .options
      .seconds
      .zip(self.opened)
      .is_some_and(|(limit, opened)| opened.elapsed().as_secs_f64() >= limit);

    if out_of_time {
      event_loop.exit();
    }

    if let (Some(retry_at), Some(session)) = (self.retry_at, &self.session)
      && Instant::now() >= retry_at
    {
      self.retry_at = None;
      event_loop.set_control_flow(ControlFlow::Poll);
      session.window.request_redraw();
    }
  }

  fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
    if let Err(error) = self.finish() {
      self.failure.get_or_insert(error);
    }
  }
}
