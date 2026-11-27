//! The lamps and the rooms near the camera.
//!
//! - `room_lights.rs`: [`RoomLights`], the frame's lamps lit by the hour, and the rooms.
//! - `listed_lights.rs`: the rooms and the lamps round a place, as they stand on the map.

mod listed_lights;
mod room_lights;

pub use room_lights::RoomLights;
