//! What is held to a time on the clock: each test here measures how long a part of the
//! game takes, as the window would feel it.
//!
//! These are a test target of their own, apart from `plain`, because cargo runs one test
//! target at a time but the tests of one target together: among the other two hundred
//! tests of `plain`, each busy on every core, a step that takes 2 ms alone was measured at
//! 12 ms and the test failed in about half the runs, for no fault of the step.
//!
//! Each module is marked `#[cfg(test)]`, which is always true in this crate, so that
//! Clippy's `allow-unwrap-in-tests` and its siblings cover the helpers the tests call. The
//! helpers are those of `plain`, shared by path.

#[cfg(test)]
#[path = "../plain/meridian.rs"]
mod meridian;
#[cfg(test)]
#[expect(
  dead_code,
  reason = "the places plain's tests use; the tests here need only some of them"
)]
#[path = "../plain/places.rs"]
mod places;
#[cfg(test)]
mod weather_step;
