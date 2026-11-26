//! The player's avatar in a world, with the camera that follows it: the simulation of one
//! frame, with no window and no GPU.
//!
//! - `player.rs`: [`Player`], the avatar, its pose and its camera, and one frame of all three.
//! - `swimmer_marks.rs`: `SwimmerMarks`, the rings and bubbles the avatar leaves in the
//!   water.
//! - `obstacles.rs`: [`Obstacles`], what stands in the avatar's way, and one frame of the
//!   avatar held to it; `ground_collision.rs`: `ground_collision`, the ground's own part.
//! - `near_buildings.rs`: [`NearBuildings`], [`NearBuilding`] and [`NearDoor`], the buildings
//!   and doors near the avatar; `door_swings.rs`: [`DoorSwings`], doors that open as it
//!   comes up; `indoor_camera.rs`: [`IndoorCamera`], the camera kept inside its room.
//! - `find_open_spot.rs`: [`find_open_spot`], a place to stand near a point.
//! - `start_player.rs`: [`start_player`] and [`pose_for_picture`], the avatar the command
//!   line asked for.

mod door_swings;
mod find_open_spot;
mod ground_collision;
mod indoor_camera;
mod near_buildings;
mod obstacles;
mod player;
mod start_player;
mod swimmer_marks;

pub use door_swings::DoorSwings;
pub use find_open_spot::find_open_spot;
pub use indoor_camera::IndoorCamera;
pub use near_buildings::{NearBuilding, NearBuildings, NearDoor};
pub use obstacles::Obstacles;
pub use player::Player;
pub use start_player::{pose_for_picture, start_player};
