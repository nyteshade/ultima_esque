//! The window program's state and its answers to winit's events.
//!
//! - `app.rs`: `App`, everything kept between events, and how a run starts and ends.
//! - `frame.rs`: drawing one frame, and `FrameOutcome`, how that went.
//! - `events.rs`: the answers to winit's events.

mod app;
mod events;
mod frame;

pub(in crate::window) use app::App;
