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
//! - `gates/`: [`GateWalk`], the avatar among the gates at the waystones, [`GateFrame`], what
//!   a frame shows of a crossing, and [`GateSight`], the gates a frame draws.
//! - `day_passes.rs`: [`day_passes`], the day moved on by the time a frame really took.
//! - `grass_focus.rs`: [`grass_focus`], where a frame's grass, flowers and crops grow round.
//! - `hud/`: [`GameHud`], the text on screen as the browser version shows it, with
//!   [`HudFacts`], [`HELP_TEXT`], [`PICTURE_SCALE`], [`room_path`], [`room_word`] and
//!   [`building_words`].
//! - `land/`: [`Land`], what stands in each chunk of a world, [`ModelBook`], the models it is
//!   drawn from, [`DungeonLevels`], each dungeon level laid out once and kept, [`new_scene`],
//!   the scene with the land on it, and [`model_view`] with
//!   [`ModelView`], one model looked at alone; [`shared_land`], the one land a run draws and
//!   walks, and [`LandSolids`] with [`land_solids`], [`SolidChunk`], [`SolidOutline`],
//!   [`SolidHit`] and [`Walker`]: where that land is solid to someone walking, and [`BuiltGround`],
//!   whoever knows its floors and steps.
//!   Every landmark stands at true scale: [`LandmarkSite`] is what stands for one, each thing
//!   a [`Standing`] of some [`Subject`], set on the ground by the footing rule ([`Footing`],
//!   [`Flight`], [`Unfit`], [`FootingReport`], [`GroundSpan`]) with a [`Plinth`], [`DoorSteps`],
//!   [`WallStretch`] or [`BridgeDeck`] where the models crate has none; [`NearSite`] is one
//!   seen from a place on the wrapping map. [`Mover`], [`MoverKey`] and [`MoverTurns`] are the
//!   parts that turn, [`PlacedMarker`] a model's marked point, and [`at_landmark`] with
//!   [`list_landmarks`] is `--landmark`.
//! - `life/`: [`LifeRun`], everything alive in the world, stepped once a frame from a
//!   [`LifeMoment`]: [`WildLife`], [`RoadLife`] with its [`CampFire`]s, [`SeaLife`],
//!   [`WorkingLife`], [`TownLife`], [`Households`], [`TapRoomLife`], [`DungeonLife`], [`WaterMarks`];
//!   [`LifeTimes`], how long
//!   each part of that step took; [`Look`] and [`hex_color`], what a
//!   person wears; [`FigureGaits`]; [`Hail`], who E speaks to; [`turned_yxz`].
//! - `options/`: [`Options`], [`LandOptions`], [`SoundOptions`], [`Mode`], [`ViewKind`], [`WeatherOptions`] and [`USAGE`]: the command
//!   line.
//! - `starting_camera.rs`: [`starting_camera`], where the free camera starts.
//! - `player/`: [`Player`], the avatar with its pose and its camera, one frame at a time;
//!   [`Below`], the avatar down in a dungeon level; [`Obstacles`], what stands in its way; [`NearBuildings`], [`NearBuilding`] and [`NearDoor`],
//!   the buildings and doors near it; [`DoorSwings`], doors opening as it comes up;
//!   [`IndoorCamera`], the camera kept inside its room; [`find_open_spot`], [`starting_place`], [`start_player`] and
//!   [`pose_for_picture`].
//! - `screenshot.rs`: [`screenshot`], one frame with no window, written as a PNG, and
//!   [`picture`], the same frame handed back.
//! - `picture.rs`: [`Picture`], a drawn frame as plain bytes.
//! - `outdoors.rs`: [`outdoors`], the light, the haze and the reach of the view for a frame,
//!   and `standpoint.rs`: [`Standpoint`], where it is seen from.
//! - `weather/`: [`WeatherRun`], the weather of a run, stepped frame by frame, with
//!   [`WeatherNow`], what the light reads of it; [`ChimneySmoke`], the chimneys' smoke, and
//!   [`HearthSmoke`], the smoke of the fires inside the rooms near the camera, each puff
//!   placed by [`hearth_puff_at`];
//!   [`weather_frame`] and [`weather_ahead`], how every way of drawing a frame steps them;
//!   [`WeatherTimes`], how long each part of that step took.
//! - `bench/`: [`BenchRoute`], [`Route`], [`WalkRoute`], [`BenchPilot`], [`RouteFlight`],
//!   [`RouteWalk`], [`BenchFrame`], [`Followed`], [`FrameWater`], [`FrameLine`], [`FrameLog`],
//!   [`FrameStats`], [`BenchRecord`] and [`offscreen_bench`]: following a fixed route and
//!   measuring it.
//! - `sound/`: [`GameSound`], the window's sound through the audio device, with
//!   [`SOUND_SEED`]; [`Hearer`], who listens, and [`HeardRoom`], the room they stand in;
//!   [`render_sound`] with [`SoundReport`] and
//!   [`inside_building`], `--render-sound`.
//! - `window/`: [`run_window`], [`Key`], [`HeldKeys`], [`KeyBindings`], [`Command`],
//!   [`FlyControls`], [`FlyKey`], [`FrameMeter`] and [`FrameSummary`]: the program in a
//!   window; [`MouseHold`], [`MouseCue`] and [`MouseAction`]: who has the mouse there.

mod bench;
mod day_passes;
mod detail_governor;
mod frame_budget;
mod frame_limit;
mod frame_steps;
mod frame_target;
mod game_error;
mod gates;
mod grass_focus;
mod hud;
mod land;
mod life;
mod lights;
mod main_display;
mod options;
mod outdoors;
mod picture;
mod player;
mod run;
mod screenshot;
mod sound;
mod standpoint;
mod starting_camera;
mod weather;
mod window;

pub use bench::{
  BenchFrame, BenchPilot, BenchRecord, BenchRoute, FIXED_STEP_SECONDS, Followed, FrameLine,
  FrameLog, FrameStats, FrameWater, Route, RouteFlight, RouteWalk, WalkRoute, offscreen_bench,
  town_walk,
};
pub use day_passes::day_passes;
pub use detail_governor::DetailGovernor;
pub use frame_budget::FrameBudget;
pub use frame_limit::FrameLimit;
pub use frame_steps::{FrameSteps, LOGGED_FROM_MILLISECONDS};
pub use frame_target::{Display, FrameTarget, TargetSource};
pub use game_error::GameError;
pub use gates::{GateFrame, GateSight, GateWalk};
pub use grass_focus::grass_focus;
pub use hud::{GameHud, HELP_TEXT, HudFacts, PICTURE_SCALE, building_words, room_path, room_word};
pub use land::{
  BridgeDeck, BuiltGround, DRY_ABOVE_SEA, DoorSteps, DungeonLevels, FOOTING_STONE, Flight, Footing,
  FootingReport, Found, GroundSpan, Land, LandSolids, LandmarkSite, MOST_FALL, Making, ModelBook,
  ModelView, Mover, MoverKey, MoverTurns, NearSite, PLINTH_PROUD, PROP_CLEAR, PlacedMarker, Plinth,
  SITE_REACH, SolidChunk, SolidHit, SolidOutline, Standing, Subject, Unfit, Walker, WallStretch,
  at_landmark, land_solids, list_landmarks, model_view, new_scene, shared_land,
};
pub use life::{
  CampFire, DungeonLife, DungeonView, FigureGaits, Hail, Households, LifeMoment, LifeRun,
  LifeTimes, Look, RoadLife, SeaLife, TapRoomLife, TownLife, WaterMarks, WildLife, WorkingLife,
  below_landmark, below_landmark_by, hex_color, level_model_name, turned_yxz,
};
pub use lights::RoomLights;
pub use main_display::main_display_millihertz;
pub use options::{
  DetailChoice, LandOptions, Mode, Options, SoundOptions, USAGE, ViewKind, WeatherOptions,
};
pub use outdoors::outdoors;
pub use picture::Picture;
pub use player::{
  Below, DoorSwings, IndoorCamera, NearBuilding, NearBuildings, NearDoor, Obstacles, Player, Use,
  find_open_spot, pose_for_picture, start_player, starting_place,
};
pub use run::run;
pub use screenshot::{picture, screenshot};
pub use sound::{
  GameSound, HeardRoom, Hearer, SOUND_SEED, SoundReport, inside_building, render_sound,
};
pub use standpoint::Standpoint;
pub use starting_camera::starting_camera;
pub use weather::{
  ChimneySmoke, HEARTH_PUFFS, HEARTH_RISE, HearthPuff, HearthSmoke, WeatherNow, WeatherRun,
  WeatherTimes, hearth_puff_at, weather_ahead, weather_frame,
};
pub use window::{
  BOOST_METERS_PER_SECOND, Command, FlyControls, FlyKey, FrameMeter, FrameSummary, HeldKeys, Key,
  KeyBindings, MOST_WINDOW_PIXELS, MOST_WINDOW_SCALE, MouseAction, MouseCue, MouseHold,
  fitted_render_scale, fitted_scale, run_window,
};
