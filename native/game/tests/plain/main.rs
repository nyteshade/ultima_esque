//! Everything in `game` that needs no window and no GPU: reading the command line and route
//! files, flying and walking a route, the player's frame, the marks a swimmer leaves, the
//! keys, the flight controls, the figures a bench reports, the weather of a run, and the text
//! on screen. The
//! places the tests use are found by rule (`places.rs`), never written down as tiles.
//!
//! Each module is marked `#[cfg(test)]`, which is always true in this crate, so that Clippy's
//! `allow-unwrap-in-tests` and its siblings cover the helpers the tests call.

#[cfg(test)]
mod below;
#[cfg(test)]
mod bench_record;
#[cfg(test)]
mod bench_route;
#[cfg(test)]
mod controls;
#[cfg(test)]
mod detail_governor;
#[cfg(test)]
mod fitted_scale;
#[cfg(test)]
mod fly_controls;
#[cfg(test)]
mod frame_budget;
#[cfg(test)]
mod frame_line;
#[cfg(test)]
mod frame_meter;
#[cfg(test)]
mod frame_stats;
#[cfg(test)]
mod frame_target;
#[cfg(test)]
mod gates;
#[cfg(test)]
mod grass_route;
#[cfg(test)]
mod hearth_smoke;
#[cfg(test)]
mod hud;
#[cfg(test)]
mod indoors;
#[cfg(test)]
mod inn_storeys;
#[cfg(test)]
mod inside_spot;
#[cfg(test)]
mod land;
#[cfg(test)]
mod land_sites;
#[cfg(test)]
mod land_solids;
#[cfg(test)]
mod looks;
#[cfg(test)]
mod meridian;
#[cfg(test)]
mod mouse_hold;
#[cfg(test)]
mod obstacles;
#[cfg(test)]
mod options;
#[cfg(test)]
mod outdoors;
#[cfg(test)]
mod places;
#[cfg(test)]
mod player;
#[cfg(test)]
mod route;
#[cfg(test)]
#[cfg(test)]
mod route_flight;
#[cfg(test)]
mod shipped_walks;
#[cfg(test)]
mod solid_props;
#[cfg(test)]
mod sound;
#[cfg(test)]
mod starting_camera;
#[cfg(test)]
mod swimmer;
#[cfg(test)]
mod tap_room;
#[cfg(test)]
mod tap_room_seats;
#[cfg(test)]
mod tap_room_setup;
#[cfg(test)]
mod walked_route;
#[cfg(test)]
mod water_marks;
#[cfg(test)]
mod weather;
#[cfg(test)]
mod weather_step;
#[cfg(test)]
mod window_lamps;
