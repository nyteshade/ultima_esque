//! One frame's picture: the shadow maps, the ground, the avatar and the sky drawn as light,
//! then brought onto the screen.
//!
//! - `scene.rs`: [`Scene`], everything that is drawn; `draw.rs`: the passes that draw it;
//!   `between_frames.rs`: its text, loose models and detail, set between frames.
//! - `scene_frame.rs`: [`SceneFrame`], what one frame shows.
//! - `scene_air.rs`: [`SceneAir`], the light, the haze and the reach of the view.
//! - `scene_water.rs`: [`SceneWater`], the tide, the waves and what a swimmer has left.
//! - `ground_readiness.rs`: [`GroundReadiness`], how much of the ground a frame waits for.
//! - `scene_report.rs`: [`SceneReport`], what preparing a frame did.
//! - `target_shape.rs`: [`TargetShape`], the size and format of what is drawn into.
//! - `frame_uniform.rs` and `frame.wgsl`: `FrameUniform`, what every shader is told each
//!   frame; `lit.wgsl`: how a matt surface out of doors is lit, shadowed and hazed.
//! - `glossy.wgsl`: how a surface with a sheen is; `gloss.rs`: `gloss_constants`, the
//!   figures of it; `dfg_table.rs`: the table of what such a surface mirrors.
//! - `light.rs`: `Light`, the light a surface sends back.
//! - `lamp.rs`: [`Lamp`], a light that is neither the sun nor the sky; `lit_room.rs`:
//!   [`LitRoom`], the inside of a room as the light sees it; `light_list.rs`: `LightList`,
//!   the frame's lamps and rooms on the GPU.
//! - `hdr_target.rs`: `HdrTarget`, the picture before the tone curve.
//! - `depth_buffer.rs`: `DepthBuffer`, which keeps near ground in front of far ground.

mod between_frames;
mod depth_buffer;
mod dfg_table;
mod draw;
mod frame_uniform;
mod gloss;
mod ground_readiness;
mod hdr_target;
mod lamp;
mod light;
mod light_list;
mod lit_room;
mod scene;
mod scene_air;
mod scene_frame;
mod scene_report;
mod scene_water;
mod target_shape;

pub use between_frames::LEAST_RENDER_SCALE;
pub(crate) use depth_buffer::DepthBuffer;
pub(crate) use frame_uniform::{FRAME_WGSL, FrameUniform, GLOSSY_WGSL, LIT_WGSL};
pub(crate) use gloss::gloss_constants;
pub use ground_readiness::GroundReadiness;
pub(crate) use hdr_target::HdrTarget;
pub use lamp::Lamp;
pub use light_list::{MOST_LAMPS, MOST_OUTDOOR_LAMPS, MOST_ROOMS};
pub use lit_room::LitRoom;
pub use scene::Scene;
pub use scene_air::SceneAir;
pub use scene_frame::SceneFrame;
pub use scene_report::SceneReport;
pub use scene_water::SceneWater;
pub use target_shape::TargetShape;
