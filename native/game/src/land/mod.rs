//! What stands on the land: which model each thing is drawn from and where each stands.
//! No GPU: the renderer asks [`Land`] chunk by chunk from its builder threads.
//!
//! - `model_book.rs`: [`ModelBook`], every model under one number, built the first time
//!   it is asked for; `making.rs`: [`Making`], whether a question may build what is
//!   missing; `found.rs`: [`Found`], an answer from what is built and whether it was all.
//! - `land.rs`: [`Land`], what stands in each chunk of a world, where a landmark has
//!   built on the ground, and the moving parts and marked points near a place;
//!   `land_things.rs`: what the renderer's builder threads ask [`Land`] for, chunk by
//!   chunk (its `ThingSource`).
//! - `new_scene.rs`: [`new_scene`], the scene of a world with its land on it.
//! - `model_view.rs`: [`model_view`] and [`ModelView`], one model looked at alone.
//! - `landmark_view.rs`: [`at_landmark`] and [`list_landmarks`], `--landmark NAME`.
//! - `chunk_props.rs`: the props of one chunk, from the world's prop records.
//! - `chunk_fixtures.rs`: the hedges, signposts and bridge decks of one chunk.
//! - `dungeon_levels.rs`: [`DungeonLevels`], each dungeon level laid out once and kept,
//!   by the name its model is kept under, so that a thread that draws only reads it.
//! - `landmark_site.rs`: [`LandmarkSite`], everything that stands for one landmark, and
//!   `near_site.rs`: [`NearSite`], the same as seen from a place on a map that repeats.
//! - `site_fitter.rs`: standing a landmark's things on the ground, each only where the
//!   ground takes it; `paved_rect.rs`: a rectangle of paved ground.
//! - `ground.rs`: [`GroundSpan`] and the ground measured in metres.
//! - `footing.rs`: [`footing`], [`Footing`], [`Flight`] and [`Unfit`], the rule by which
//!   a building meets its ground, with its figures; `footing_report.rs`:
//!   [`FootingReport`], what fitting a landmark came to.
//! - `subject.rs`: [`Subject`], what a standing thing is, and `standing.rs`:
//!   [`Standing`], one thing standing on the land.
//! - `built/`: [`WallStretch`], [`Plinth`], [`DoorSteps`] and [`BridgeDeck`], what the
//!   land builds where the models crate has no model.
//! - `mover.rs`: [`Mover`] and [`MoverKey`], a part that turns; `mover_turns.rs`:
//!   [`MoverTurns`], those parts as each frame draws them; `quaternion.rs`: turns.
//! - `placed_marker.rs`: [`PlacedMarker`], a model's marked point on the map, and
//!   `marker_cache.rs`: [`MarkerCache`], every such point worked out once and kept.
//! - `solid_land.rs`: [`shared_land`], the one land a run draws and walks, and
//!   [`land_solids`]; `land_solids.rs`: [`LandSolids`], where that land is solid to
//!   someone walking, from `solid_chunk.rs`: [`SolidChunk`], `solid_outline.rs`:
//!   [`SolidOutline`], `solid_hit.rs`: [`SolidHit`] and `solid_walker.rs`: [`Walker`];
//!   `chunk_work.rs`: one chunk's outlines worked out, on the frame's thread or its own.
//! - `solid_ground.rs`: [`BuiltGround`], whoever knows what ground has been built, and
//!   `indoor_floors.rs`: the land's own answer, its floors, plinths and steps.

mod built;
mod chunk_fixtures;
mod chunk_props;
mod chunk_work;
mod dungeon_levels;
mod footing;
mod footing_report;
mod found;
mod ground;
mod indoor_floors;
mod land;
mod land_solids;
mod land_things;
mod landmark_site;
mod landmark_view;
mod making;
mod marker_cache;
mod model_book;
mod model_view;
mod mover;
mod mover_turns;
mod near_site;
mod new_scene;
mod paved_rect;
mod placed_marker;
mod quaternion;
mod site_fitter;
mod solid_chunk;
mod solid_ground;
mod solid_hit;
mod solid_land;
mod solid_outline;
mod solid_walker;
mod standing;
mod subject;

pub use built::{BridgeDeck, DoorSteps, Plinth, WallStretch};
pub use dungeon_levels::DungeonLevels;
pub use footing::{DRY_ABOVE_SEA, FOOTING_STONE, Flight, Footing, MOST_FALL, PLINTH_PROUD, Unfit};
pub use footing_report::FootingReport;
pub use found::Found;
pub use ground::GroundSpan;
pub use land::{Land, PROP_CLEAR, SITE_REACH};
pub use land_solids::LandSolids;
pub use landmark_site::{LandmarkSite, SiteGrounds};
pub use landmark_view::{at_landmark, list_landmarks};
pub use making::Making;
pub use model_book::ModelBook;
pub use model_view::{ModelView, model_view};
pub use mover::{Mover, MoverKey};
pub use mover_turns::MoverTurns;
pub use near_site::NearSite;
pub use new_scene::new_scene;
pub use placed_marker::PlacedMarker;
pub(crate) use quaternion::{about, after};
pub use solid_chunk::SolidChunk;
pub use solid_ground::BuiltGround;
pub use solid_hit::SolidHit;
pub use solid_land::{land_solids, shared_land};
pub use solid_outline::SolidOutline;
pub use solid_walker::Walker;
pub use standing::Standing;
pub use subject::Subject;
