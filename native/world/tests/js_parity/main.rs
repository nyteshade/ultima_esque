//! Holds every port in `world` to the answers its JavaScript original gives.
//!
//! `tools/fixtures/` runs the JavaScript over fixed inputs and writes the answers to
//! `native/fixtures/*.json`; each module here reads one of those files, runs the Rust
//! port over the same inputs and requires the same bits, except for the platform's own
//! `sin`, `cos`, `tan`, `atan2`, `pow` and `exp` in `js_number`, which are held to the one
//! tolerance of `Fixture::check_close`.
//!
//! Each module is marked `#[cfg(test)]`, which is always true in this crate. Clippy's
//! `allow-unwrap-in-tests`, `allow-expect-in-tests` and `allow-panic-in-tests` cover only
//! `#[test]` functions and `#[cfg(test)]` modules, so without the mark every helper that
//! a test calls would be held to the rule for shipped code.

#[cfg(test)]
mod grid;
#[cfg(test)]
mod js_number;
#[cfg(test)]
mod noise;
#[cfg(test)]
mod prop_record;
#[cfg(test)]
mod rng;
#[cfg(test)]
mod sampler_whole_map;
#[cfg(test)]
mod world_sampler;
#[cfg(test)]
mod wrap;
