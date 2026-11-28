//! The window program's state and its answers to winit's events.
//!
//! - `app.rs`: `App`, everything kept between events, and how a run starts and ends.
//! - `frame.rs`: drawing one frame, and `FrameOutcome`, how that went.
//! - `events.rs`: the answers to winit's events.
//! - `mouse.rs`: carrying out what the mouse rule decides: taking the cursor and letting it go.

mod app;
mod below_steps;
mod detail;
mod drawn_below;
mod events;
mod frame;
mod missed;
mod mouse;
mod present;
mod use_key;

pub(in crate::window) use app::App;
