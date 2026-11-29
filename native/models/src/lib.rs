//! Everything that stands on the land, as generated geometry: props, buildings built
//! inside and out from one plan, furniture, settlements and dungeons. No GPU and no
//! window: a renderer copies the meshes into its own buffers.
//!
//! Units are metres (one map tile is ten). x runs east, y up, z south; a model stands on
//! y = 0 with its middle over the origin and its front to the south.
//!
//! - `math`, `shape` and `mesh` are the foundation: points and placements, bare shapes
//!   (boxes, lathed and swept things, lumps, sheets, the lattice walls are cut from), and
//!   the painted mesh with the checks that hold it to being a real surface.
//! - `detail` is the levels of detail every generator builds at, and `model` what a
//!   finished model carries: meshes, moving parts, collision outlines and markers.
//! - `prop` is the trees, shrubs, rocks and small growth of the world file's prop
//!   records; `furniture`, `yard` and `landmark` are what stands in rooms, in streets
//!   and alone on the land.
//! - `building` is the heart: one [`BuildingPlan`] from which a building's fabric, its
//!   contents, its collision and where a walker may stand are all generated, so the
//!   inside is the outside less the walls and every door fits its doorway.
//! - `site` lays buildings out as villages, towns, a keep, a citadel and a harbour;
//!   `dungeon` builds the levels under caves and ruins.
//! - `life` is what lives on the land: people and animals as meshes hung on bones, which
//!   a renderer poses as the rules move them, and the ship and the camp they bring.
//! - `catalog` lists every model with its triangle count at each level; `export`
//!   writes a model as a PLY file to look at (and `examples/preview` draws one).
//!
//! Every area is a private folder and everything public is re-exported here by name, so
//! a name is found by reading this one list.

mod building;
mod catalog;
mod detail;
mod dungeon;
mod export;
mod furniture;
mod landmark;
mod life;
mod math;
mod mesh;
mod model;
mod number;
mod prop;
mod shape;
mod site;
mod yard;

pub use building::{
  Axis, BuildingKind, BuildingPlan, BuildingStyle, CHIMNEY_ABOVE_RIDGE, CHIMNEY_IN_ROOM,
  CHIMNEY_SIDE, Chimney, Climb, ClimbKind, DOOR_APPROACH, DOOR_CLEARANCE, DOOR_FRAME,
  DOOR_HINGE_BEHIND, DOOR_SETBACK, DOOR_STOP, DOOR_SWING, DOOR_THICKNESS, DOOR_THRESHOLD,
  DOOR_UNDERCUT, DoorSize, ENTRY_INSET, FLOOR_RISE, FLOOR_THICKNESS, FLUE_SIDE, FOOTING_DEPTH,
  Fill, Footprint, LADDER_GOING, LADDER_RISE, LANDING, LEAST_HEADROOM, LEAST_PIER, LEAST_REACH,
  LINTEL_DEPTH, LeafBox, Materials, NEWEL_RADIUS, OFFSET_COURSE, Opening, PARTITION_THICKNESS,
  Partition, Placed, PlanFault, RidgeAxis, Roof, RoofForm, Room, RoomUse, SLIT_HEIGHT, SLIT_WIDTH,
  SPIRE_PITCH, STAIR_HEADROOM, STAIR_WIDTH, STEP_GOING, STEP_RISE, SpiralFlight, Stair, Stairwell,
  StandingRoom, THATCH_PITCH, TILE_PITCH, WALKER_HEIGHT, WALKER_KNEE, WALKER_RADIUS, WINDOW_HEIGHT,
  WINDOW_SILL, WINDOW_WIDTH, Walk, WallBuild, WallRef, WallSide, WindowFill, WindowGlass,
  house_way,
};
pub use catalog::{CatalogEntry, catalog, model_names, named_ladder, named_lods, named_model};
pub use detail::{
  Detail, FIELD_OF_VIEW_DEGREES, Lod, LodChain, LodLadder, LodRung, Modelled, SCREEN_PIXELS_TALL,
};
pub use dungeon::{DungeonKind, DungeonLevel};
pub use export::{ply_bytes, write_ply};
pub use furniture::{Extent, Piece, Standing};
pub use landmark::{MILL_SAIL_LENGTH, Monument};
pub use life::{
  Bone, CHIN, Camp, Cog, Dye, EYE_COLOURS, EyeColour, EyeFit, HAIR_COLOURS, HairColour, HairStyle,
  Hand, HandGrip, HandSize, Handle, HeadMeasure, Hung, LifeKind, LifeMesh, LifeModel, LifePiece,
  LifeRung, LifeVertex, MAN_CHEST, MAN_CHEST_DEPTH, MAN_HEAD, MAN_HEIGHT, MAN_HIPS, MAN_SHOULDERS,
  MAN_WAIST, NECK, SKIN_TONES, SkinTone, Species, WOMAN_CHEST, WOMAN_CHEST_DEPTH, WOMAN_HEAD,
  WOMAN_HEIGHT, WOMAN_HIPS, WOMAN_SHOULDERS, WOMAN_WAIST, eye_colour_of, eye_fit, hair_colour_of,
  hand, head_of_style, head_only, head_skull, lying_drop, rest_offsets, skin_tone_of,
  skull_distance,
};
pub use math::{Frame, Vec3};
pub use mesh::{Bounds, Mesh, MeshFault, Paint, Shading, Surface, Vertex, Wind};
pub use model::{Collider, ColliderShape, Marker, MarkerKind, Model, Motion, MovingPart};
pub use prop::{PROP_VARIANTS, Prop, PropSize, PropSpecies};
pub use shape::{
  Lattice, LatticeFace, LatticeSide, LatticeSkin, Shape, Station, ball, bevel_block, block,
  capsule, circle_outline, cone, cuboid, cylinder, frustum, lathe, lump, prism, quad_sheet, ribbon,
  sweep, torus, triangulate, tube,
};
pub use site::{CurtainWall, Site, SiteKind, SitePart, SiteThing};
pub use yard::{HedgeGrowth, YardItem};
