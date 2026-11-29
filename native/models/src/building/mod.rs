//! Buildings, each built inside and out from one plan.

mod building_kind;
mod building_plan;
mod building_style;
mod chimney;
mod chimney_mesh;
mod climb;
mod climbs;
mod contents;
mod coping;
mod door;
mod door_leaf;
mod door_mesh;
mod extras;
mod fabric;
mod flight_mesh;
mod floors;
mod footprint;
mod furnish;
mod furnisher;
mod furnishing;
mod gable_frame;
mod house_way;
mod joinery;
mod kinds;
mod lay;
mod masonry;
mod materials;
mod opening;
mod opening_dressing;
mod opening_frame;
mod partition;
mod placed;
mod plan_check;
mod plan_fault;
mod plinth;
mod roof;
mod roof_caps;
mod roof_gable;
mod roof_headroom;
mod roof_ridge;
mod roof_spire;
mod roof_thatch;
mod roof_timbers;
mod roof_units;
mod roofing;
mod room;
mod shell;
mod shell_lattice;
mod shutters;
mod solids;
mod stair;
mod stair_colliders;
mod stairs_mesh;
mod stairwell;
mod standing_room;
mod timber_frame;
mod wall_colliders;
mod wall_panel;
mod wall_side;
mod waypoints;
mod window_light;
mod window_mesh;

pub use building_kind::BuildingKind;
pub use building_plan::{
  BuildingPlan, FLOOR_RISE, FLOOR_THICKNESS, FOOTING_DEPTH, NEWEL_RADIUS, OFFSET_COURSE,
};
pub use building_style::BuildingStyle;
pub use chimney::{CHIMNEY_ABOVE_RIDGE, CHIMNEY_IN_ROOM, CHIMNEY_SIDE, Chimney, FLUE_SIDE};
pub use climb::{Climb, ClimbKind};
pub use door::{
  DOOR_CLEARANCE, DOOR_FRAME, DOOR_HINGE_BEHIND, DOOR_SETBACK, DOOR_STOP, DOOR_SWING,
  DOOR_THICKNESS, DOOR_THRESHOLD, DOOR_UNDERCUT, DoorSize, LeafBox,
};
pub use fabric::DOOR_APPROACH;
pub use footprint::Footprint;
pub use house_way::house_way;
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
pub use roof_headroom::LEAST_HEADROOM;
pub use room::{Room, RoomUse};
pub use solids::{WALKER_HEIGHT, WALKER_KNEE};
pub use stair::{LADDER_GOING, LADDER_RISE, STAIR_WIDTH, STEP_GOING, STEP_RISE, Stair};
pub use stair_colliders::LANDING;
pub use stairwell::{STAIR_HEADROOM, SpiralFlight, Stairwell};
pub use standing_room::{StandingRoom, WALKER_RADIUS, Walk};
pub use wall_side::WallSide;
pub use waypoints::ENTRY_INSET;
pub use window_light::WindowGlass;
