//! The program: options, the window and its frame loop, screenshots and benches.
//!
//! This file is the index: one line per file or folder, each holding the one thing it is named
//! for. `main.rs` only calls [`run`].
//!
//! - `run.rs`: [`run`], which does the job the command line asked for.
//! - `game_error.rs`: [`GameError`], every way the program can fail.
//! - `frame_budget.rs`: [`FrameBudget`], how long a frame may take at a display's refresh
//!   rate, the one place every such line comes from, and `frame_limit.rs`:
//!   [`FrameLimit`], which line a time is held to.
//! - `detail_governor.rs`: [`DetailGovernor`], which keeps the picture as detailed as the
//!   machine draws at a steady rate.
//! - `frame_target.rs`: [`FrameTarget`], [`TargetSource`] and [`Display`]: which rate a run is
//!   held to and where it came from (`--target-hz`, else the monitor, else a named fallback);
//!   `main_display.rs`: [`main_display_millihertz`], the main display's rate with no window.
//! - `grass_focus.rs`: [`grass_focus`], where a frame's grass, flowers and crops grow round.
//! - `land/`: [`Land`], what stands in each chunk of a world, [`ModelBook`], the models it is
//!   drawn from, [`new_scene`], the scene with the land on it, and [`model_view`] with
//!   [`ModelView`], one model looked at alone; [`shared_land`], the one land a run draws and
//!   walks, and [`LandSolids`] with [`land_solids`], [`SolidChunk`], [`SolidOutline`],
//!   [`SolidHit`] and [`Walker`]: where that land is solid to someone walking.
//!   Every landmark stands at true scale: [`LandmarkSite`] is what stands for one, each thing
//!   a [`Standing`] of some [`Subject`], set on the ground by the footing rule ([`Footing`],
//!   [`Flight`], [`Unfit`], [`FootingReport`], [`GroundSpan`]) with a [`Plinth`], [`DoorSteps`],
//!   [`WallStretch`] or [`BridgeDeck`] where the models crate has none; [`NearSite`] is one
//!   seen from a place on the wrapping map. [`Mover`], [`MoverKey`] and [`MoverTurns`] are the
//!   parts that turn, [`PlacedMarker`] a model's marked point, and [`at_landmark`] with
//!   [`list_landmarks`] is `--landmark`.
//! - `options/`: [`Options`], [`LandOptions`], [`Mode`], [`ViewKind`], [`Weather`] and [`USAGE`]: the command
//!   line.
//! - `starting_camera.rs`: [`starting_camera`], where the free camera starts.
//! - `player/`: [`Player`], the avatar with its pose and its camera, one frame at a time;
//!   [`Obstacles`], what stands in its way; [`find_open_spot`], [`start_player`] and
//!   [`pose_for_picture`].
//! - `screenshot.rs`: [`screenshot`], one frame with no window, written as a PNG, and
//!   [`picture`], the same frame handed back.
//! - `picture.rs`: [`Picture`], a drawn frame as plain bytes.
//! - `outdoors.rs`: [`outdoors`], the light, the haze and the reach of the view for a frame.
//! - `bench/`: [`BenchRoute`], [`Route`], [`WalkRoute`], [`BenchPilot`], [`RouteFlight`],
//!   [`RouteWalk`], [`BenchFrame`], [`Followed`], [`FrameWater`], [`FrameLine`], [`FrameLog`],
//!   [`FrameStats`], [`BenchRecord`] and [`offscreen_bench`]: following a fixed route and
//!   measuring it.
//! - `window/`: [`run_window`], [`Key`], [`HeldKeys`], [`KeyBindings`], [`Command`],
//!   [`FlyControls`], [`FlyKey`], [`FrameMeter`] and [`FrameSummary`]: the program in a
//!   window.

mod bench;
mod detail_governor;
mod frame_budget;
mod frame_limit;
mod frame_target;
mod game_error;
mod grass_focus;
mod land;
mod main_display;
mod options;
mod outdoors;
mod picture;
mod player;
mod run;
mod screenshot;
mod starting_camera;
mod window;

pub use bench::{
  BenchFrame, BenchPilot, BenchRecord, BenchRoute, FIXED_STEP_SECONDS, Followed, FrameLine,
  FrameLog, FrameStats, FrameWater, Route, RouteFlight, RouteWalk, WalkRoute, offscreen_bench,
};
pub use detail_governor::DetailGovernor;
pub use frame_budget::FrameBudget;
pub use frame_limit::FrameLimit;
pub use frame_target::{Display, FrameTarget, TargetSource};
pub use game_error::GameError;
pub use grass_focus::grass_focus;
pub use land::{
  BridgeDeck, DRY_ABOVE_SEA, DoorSteps, FOOTING_STONE, Flight, Footing, FootingReport, GroundSpan,
  Land, LandSolids, LandmarkSite, MOST_FALL, ModelBook, ModelView, Mover, MoverKey, MoverTurns,
  NearSite, PLINTH_PROUD, PROP_CLEAR, PlacedMarker, Plinth, SITE_REACH, SolidChunk, SolidHit,
  SolidOutline, Standing, Subject, Unfit, Walker, WallStretch, at_landmark, land_solids,
  list_landmarks, model_view, new_scene, shared_land,
};
pub use main_display::main_display_millihertz;
pub use options::{DetailChoice, LandOptions, Mode, Options, USAGE, ViewKind, Weather};
pub use outdoors::outdoors;
pub use picture::Picture;
pub use player::{Obstacles, Player, find_open_spot, pose_for_picture, start_player};
pub use run::run;
pub use screenshot::{picture, screenshot};
pub use starting_camera::starting_camera;
pub use window::{
  BOOST_METERS_PER_SECOND, Command, FlyControls, FlyKey, FrameMeter, FrameSummary, HeldKeys, Key,
  KeyBindings, run_window,
};
