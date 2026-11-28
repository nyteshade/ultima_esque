//! The player's avatar in a world, with the camera that follows it: the simulation of one
//! frame, with no window and no GPU.
//!
//! - `player.rs`: [`Player`], the avatar, its pose and its camera, and one frame of all three.
//! - `below.rs`: [`Below`], the avatar down in a dungeon level, and a further `impl Player`:
//!   going down into one and coming back out; `use_at.rs`: [`Use`], what E does where the
//!   avatar stands.
//! - `landing.rs`: a further `impl Player`: landing from flight.
//! - `gate_passage.rs`: a further `impl Player`: the avatar told the hour, carried through
//!   a gate at a waystone, and what a frame shows of that.
//! - `room_heard.rs`: a further `impl Player`: which building's room the avatar is in, for
//!   the sound.
//! - `room_seen.rs`: a further `impl Player`: which building and room the avatar is in,
//!   for the readout.
//! - `swimmer_marks.rs`: `SwimmerMarks`, the rings and bubbles the avatar leaves in the
//!   water.
//! - `obstacles.rs`: [`Obstacles`], what stands in the avatar's way, and one frame of the
//!   avatar held to it; `ground_collision.rs`: `ground_collision`, the ground's own part.
//! - `near_buildings.rs`: [`NearBuildings`], [`NearBuilding`] and [`NearDoor`], the buildings
//!   and doors near the avatar; `door_swings.rs`: [`DoorSwings`], doors that open as it
//!   comes up; `indoor_camera.rs`: [`IndoorCamera`], the camera kept inside its room.
//! - `starting_place.rs`: [`starting_place`], where the avatar is first set down.
//! - `find_open_spot.rs`: [`find_open_spot`], a place to stand near a point.
//! - `start_player.rs`: [`start_player`] and [`pose_for_picture`], the avatar the command
//!   line asked for.

mod below;
mod door_swings;
mod find_open_spot;
mod gate_passage;
mod ground_collision;
mod indoor_camera;
mod landing;
mod near_buildings;
mod obstacles;
mod player;
mod room_heard;
mod room_seen;
mod start_player;
mod starting_place;
mod swimmer_marks;
mod use_at;

pub use below::Below;
pub use door_swings::DoorSwings;
pub use find_open_spot::find_open_spot;
pub use indoor_camera::IndoorCamera;
pub use near_buildings::{NearBuilding, NearBuildings, NearDoor};
pub use obstacles::Obstacles;
pub use player::Player;
pub(crate) use start_player::DIVE;
pub use start_player::{pose_for_picture, start_player};
pub use starting_place::starting_place;
pub use use_at::Use;
