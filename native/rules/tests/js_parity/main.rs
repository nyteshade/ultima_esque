//! Holds every port in `rules` to the answers its JavaScript original gives.
//!
//! `tools/fixtures/` runs the JavaScript over fixed inputs and writes the answers to
//! `native/fixtures/*.json`; each module here reads one of those files, runs the Rust
//! port over the same inputs and requires the same answers. Numbers are compared bit for
//! bit, except where `Math.sin`, `Math.cos`, `Math.atan2`, `Math.pow` or `Math.exp` shows
//! in the last places of an answer, which use `Fixture::check_close` and its one
//! tolerance: where the pier meets the shore, where the mill stands, the tide, ground
//! colour, daylight, the figure's pose, the camera rig, the avatar's heading, the walks in
//! which the camera turns, and of phase 3 the air, the sky, the moon's face and the colours
//! of the lights. Collision, every walk in which the camera does not turn, the day's
//! clock, the strengths of the lights and the ground the shadows cover are bit for bit. Text, flags and missing answers are always compared exactly.
//!
//! Each module is marked `#[cfg(test)]`, which is always true in this crate. Clippy's
//! `allow-unwrap-in-tests`, `allow-expect-in-tests` and `allow-panic-in-tests` cover only
//! `#[test]` functions and `#[cfg(test)]` modules, so without the mark every helper that
//! a test calls would be held to the rule for shipped code.

#[cfg(test)]
mod atmosphere;
#[cfg(test)]
mod audio;
#[cfg(test)]
mod avatar_walks;
#[cfg(test)]
mod bubble_stream;
#[cfg(test)]
mod bystanders;
#[cfg(test)]
mod camera_rig;
#[cfg(test)]
mod character;
#[cfg(test)]
mod climate;
#[cfg(test)]
mod collision;
#[cfg(test)]
mod day_clock;
#[cfg(test)]
mod daylight;
#[cfg(test)]
mod dry_ground;
#[cfg(test)]
mod flash_light;
#[cfg(test)]
mod grass;
#[cfg(test)]
mod ground_color;
#[cfg(test)]
mod harbour_site;
#[cfg(test)]
mod hedge_rule;
#[cfg(test)]
mod hours;
#[cfg(test)]
mod interiors;
#[cfg(test)]
mod land;
#[cfg(test)]
mod lighting;
#[cfg(test)]
mod map_repeat;
#[cfg(test)]
mod meridian_walks;
#[cfg(test)]
mod mill_site;
#[cfg(test)]
mod moon;
#[cfg(test)]
mod noise_textures;
#[cfg(test)]
mod people;
#[cfg(test)]
mod place_side;
#[cfg(test)]
mod refusals;
#[cfg(test)]
mod ripple_rings;
#[cfg(test)]
mod rules_world;
#[cfg(test)]
mod sea_ice;
#[cfg(test)]
mod shore;
#[cfg(test)]
mod sky;
#[cfg(test)]
mod small_talk;
#[cfg(test)]
mod support;
#[cfg(test)]
mod swimmer_rings;
#[cfg(test)]
mod tide_height;
#[cfg(test)]
mod underwater;
#[cfg(test)]
mod walk_world;
#[cfg(test)]
mod water_surface;
#[cfg(test)]
mod weather;
#[cfg(test)]
mod weather_outlook;
#[cfg(test)]
mod wet_ground;
#[cfg(test)]
mod whereabouts;
#[cfg(test)]
mod wildlife;
