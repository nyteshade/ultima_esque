//! The program in a window: the player walking the world, or a bench route followed on
//! screen.
//!
//! - `run_window.rs`: [`run_window`], which runs the event loop to its end.
//! - `app/`: `App`, the state kept between events, one frame, and the answers to winit's
//!   events.
//! - `window_session.rs`: `WindowSession`, the window with its GPU, surface and scene.
//! - `fitted_render_scale.rs`: [`fitted_render_scale`] and [`fitted_scale`], the share of
//!   the window's size its picture is drawn at when the player has not chosen one.
//! - `below_frame.rs`: `BelowFrame`, the dungeon level the avatar is down in, as a frame
//!   draws it.
//! - `pilot.rs`: `Pilot`, who moves the camera: the player or a route.
//! - `player_pilot.rs`: `PlayerPilot`, the player at the controls.
//! - `controls/`: [`Key`], [`HeldKeys`], [`KeyBindings`] and [`Command`]: keys turned into
//!   what the avatar and its camera do.
//! - `fly_controls.rs`: [`FlyControls`] and [`FlyKey`], keys and mouse turned into the free
//!   camera's flight.
//! - `frame_meter.rs`: [`FrameMeter`] and [`FrameSummary`], the frame time shown and logged.
//! - `mouse/`: [`MouseHold`], [`MouseCue`] and [`MouseAction`]: who has the mouse, the game or
//!   the desktop, decided with no window in it.
//! - `grab_cursor.rs`: `grab_cursor`, which centres, keeps and hides the cursor where it can.
//! - `release_cursor.rs`: `release_cursor`, which gives it back and shows it.

mod app;
mod below_frame;
mod controls;
mod fitted_render_scale;
mod fly_controls;
mod frame_meter;
mod grab_cursor;
mod mouse;
mod pilot;
mod player_pilot;
mod release_cursor;
mod run_window;
mod window_session;

pub use controls::{Command, HeldKeys, Key, KeyBindings};
pub use fitted_render_scale::{
  MOST_WINDOW_PIXELS, MOST_WINDOW_SCALE, fitted_render_scale, fitted_scale,
};
pub use fly_controls::{BOOST_METERS_PER_SECOND, FlyControls, FlyKey};
pub use frame_meter::{FrameMeter, FrameSummary};
pub use mouse::{MouseAction, MouseCue, MouseHold};
pub use run_window::run_window;
