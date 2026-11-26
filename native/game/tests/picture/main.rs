//! What only the drawn picture can show: each test draws a frame of the built Meridian world
//! on this machine's GPU, with no window, and measures the pixels.
//!
//! A machine with no GPU cannot draw; there each test says so and passes, since what it
//! guards cannot be judged (guideline 25: what the platform may lack is not an error).
//!
//! Each module is marked `#[cfg(test)]`, which is always true in this crate, so that Clippy's
//! `allow-unwrap-in-tests` and its siblings cover the helpers the tests call.

#[cfg(test)]
mod drawn;
#[cfg(test)]
mod foam;
#[cfg(test)]
mod row_lines;
#[cfg(test)]
mod things;
