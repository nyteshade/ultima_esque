//! Loading a world from disk: the real Meridian world, and small made-up worlds with
//! one thing wrong each.
//!
//! The modules are marked `#[cfg(test)]` (always true here) so that Clippy's
//! `allow-unwrap-in-tests` covers the helper that writes the made-up worlds.

#[cfg(test)]
mod landmarks;
#[cfg(test)]
mod loading;
#[cfg(test)]
mod terrain_color;
#[cfg(test)]
mod tiny_world;
