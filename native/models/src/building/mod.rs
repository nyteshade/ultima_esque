//! Buildings, each built inside and out from one plan.

mod building_kind;
mod building_plan;
mod building_style;
mod chimney;
mod chimney_mesh;
mod contents;
mod door;
mod door_mesh;
mod extras;
mod fabric;
mod footprint;
mod furnish;
mod furnisher;
mod furnishing;
mod kinds;
mod materials;
mod opening;
mod opening_frame;
mod partition;
mod placed;
mod plan_check;
mod plan_fault;
mod roof;
mod roof_caps;
mod roof_gable;
mod room;
mod shell;
mod shell_lattice;
mod stair;
mod stair_colliders;
mod stairs_mesh;
mod stairwell;
mod standing_room;
mod wall_colliders;
mod wall_side;
mod waypoints;
mod window_mesh;

pub use building_kind::BuildingKind;
pub use building_plan::{
  BuildingPlan, FLOOR_RISE, FLOOR_THICKNESS, FOOTING_DEPTH, NEWEL_RADIUS, OFFSET_COURSE,
};
pub use building_style::BuildingStyle;
pub use chimney::{CHIMNEY_ABOVE_RIDGE, CHIMNEY_SIDE, Chimney};
pub use door::{
  DOOR_CLEARANCE, DOOR_FRAME, DOOR_SWING, DOOR_THICKNESS, DOOR_THRESHOLD, DOOR_UNDERCUT, DoorSize,
  LeafBox,
};
pub use fabric::DOOR_APPROACH;
pub use footprint::Footprint;
pub use materials::{Materials, WallBuild};
pub use opening::{
  Fill, Opening, SLIT_HEIGHT, SLIT_WIDTH, WINDOW_HEIGHT, WINDOW_SILL, WINDOW_WIDTH, WallRef,
  WindowFill,
};
pub use partition::{Axis, PARTITION_THICKNESS, Partition};
pub use placed::Placed;
pub use plan_check::{LEAST_PIER, LEAST_REACH, LINTEL_DEPTH};
pub use plan_fault::PlanFault;
pub use roof::{RidgeAxis, Roof, RoofForm, SPIRE_PITCH, THATCH_PITCH, TILE_PITCH};
pub use room::{Room, RoomUse};
pub use stair::{STAIR_WIDTH, STEP_GOING, STEP_RISE, Stair};
pub use stair_colliders::LANDING;
pub use stairwell::{STAIR_HEADROOM, SpiralFlight, Stairwell};
pub use standing_room::{StandingRoom, WALKER_RADIUS, Walk};
pub use wall_side::WallSide;
pub use waypoints::ENTRY_INSET;
