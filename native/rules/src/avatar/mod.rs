//! The avatar's movement: walking, running, flying, swimming and diving. Mirrors
//! `createAvatar` in `renderer/avatar.js`, without the figure it moves.
//!
//! - `avatar_state.rs`: [`AvatarState`], where the avatar is and what it is doing, with
//!   setting it down, taking off and landing.
//! - `avatar_input.rs`: [`AvatarInput`], what the player is holding this frame.
//! - `avatar_world.rs`: [`AvatarWorld`], the parts of a world the avatar moves through.
//! - `notice.rs`: [`Notice`], the short messages movement raises.
//! - `step.rs`: [`step`], one frame of movement: state, input and time in, state out.

mod avatar_input;
mod avatar_state;
mod avatar_world;
mod notice;
mod step;

pub use avatar_input::AvatarInput;
pub use avatar_state::AvatarState;
pub use avatar_world::AvatarWorld;
pub use notice::Notice;
pub use step::{RUN_SPEED, WALK_SPEED, step};
