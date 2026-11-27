//! `--bench`: follow a fixed route and measure every frame.
//!
//! - `bench_route.rs`: [`BenchRoute`], a route file of either kind.
//! - `route.rs`: [`Route`], the path to fly, read from a JSON file.
//! - `walk_route.rs`: [`WalkRoute`], the path to walk.
//! - `route_flight.rs`: [`RouteFlight`], a camera's progress along a flight.
//! - `route_walk.rs`: [`RouteWalk`], the avatar's progress along a walk.
//! - `bench_pilot.rs`: [`BenchPilot`], whichever of those two a bench follows.
//! - `bench_frame.rs`: [`BenchFrame`], what one frame of a route shows.
//! - `frame_water.rs`: [`FrameWater`], the water of that frame.
//! - `frame_stats.rs`: [`FrameStats`], mean, median, percentiles and worst of some times.
//! - `bench_record.rs`: [`BenchRecord`], every frame's times and the report made from them.
//! - `frame_line.rs`: [`FrameLine`], what one frame measured, as a line of text.
//! - `frame_log.rs`: [`FrameLog`], the file `--frame-log` writes those lines to.
//! - `gpu_milliseconds.rs`: each part's GPU time, for a frame's line.
//! - `offscreen_bench.rs`: [`offscreen_bench`], the bench with no window.
//! - `town_walk.rs`: [`town_walk`], the walk the town bench follows, laid in the town as
//!   it stands; `walk_grid/`: the places of a town a walker can stand, and the ways
//!   between them.

mod bench_frame;
mod bench_pilot;
mod bench_record;
mod bench_route;
mod frame_line;
mod frame_log;
mod frame_stats;
mod frame_water;
mod gpu_milliseconds;
mod offscreen_bench;
mod route;
mod route_flight;
mod route_walk;
mod town_walk;
mod walk_grid;
mod walk_route;

pub use bench_frame::{BenchFrame, Followed};
pub use bench_pilot::BenchPilot;
pub use bench_record::BenchRecord;
pub use bench_route::BenchRoute;
pub use frame_line::FrameLine;
pub use frame_log::FrameLog;
pub use frame_stats::FrameStats;
pub use frame_water::FrameWater;
pub use offscreen_bench::offscreen_bench;
pub use route::Route;
pub use route_flight::{FIXED_STEP_SECONDS, RouteFlight};
pub use route_walk::RouteWalk;
pub use town_walk::town_walk;
pub use walk_route::WalkRoute;
