//! The program in a window: the player walking the world, or a bench route followed on
//! screen.
//!
//! - `run_window.rs`: [`run_window`], which runs the event loop to its end.
//! - `app/`: `App`, the state kept between events, one frame, and the answers to winit's
//!   events.
//! - `window_session.rs`: `WindowSession`, the window with its GPU, surface and scene.
//! - `pilot.rs`: `Pilot`, who moves the camera: the player or a route.
//! - `player_pilot.rs`: `PlayerPilot`, the player at the controls.
//! - `controls/`: [`Key`], [`HeldKeys`], [`KeyBindings`] and [`Command`]: keys turned into
//!   what the avatar and its camera do.
//! - `fly_controls.rs`: [`FlyControls`] and [`FlyKey`], keys and mouse turned into the free
//!   camera's flight.
//! - `frame_meter.rs`: [`FrameMeter`] and [`FrameSummary`], the frame time shown and logged.
//! - `grab_cursor.rs`: `grab_cursor`, which locks and hides the cursor where it can.

mod app;
mod controls;
mod fly_controls;
mod frame_meter;
mod grab_cursor;
mod pilot;
mod player_pilot;
mod run_window;
mod window_session;

pub use controls::{Command, HeldKeys, Key, KeyBindings};
pub use fly_controls::{BOOST_METERS_PER_SECOND, FlyControls, FlyKey};
pub use frame_meter::{FrameMeter, FrameSummary};
pub use run_window::run_window;
