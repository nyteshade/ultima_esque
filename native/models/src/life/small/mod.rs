//! The small creatures, one to a file, each with its bones.
//!
//! - `rabbit.rs`: [`rabbit`]. `bird.rs`: [`bird`], crow or gull on the wing.
//! - `gull.rs`: [`gull`], at rest on a post. `bat.rs`: [`bat`]. `fish.rs`: [`fish`].
//! - `hen.rs`: [`hen`]. `rat.rs`: [`rat`].
//! - `insect.rs`: [`butterfly`] and [`firefly`]. `flame.rs`: [`flame`].
//! - `paints.rs`: the paints they share.

mod bat;
mod bird;
mod fish;
mod flame;
mod gull;
mod hen;
mod insect;
mod paints;
mod rabbit;
mod rat;

pub(crate) use bat::{bat, bat_bones};
pub(crate) use bird::{bird, bird_bones};
pub(crate) use fish::{fish, fish_bones};
pub(crate) use flame::{flame, flame_bones};
pub(crate) use gull::{gull, gull_bones};
pub(crate) use hen::{hen, hen_bones};
pub(crate) use insect::{butterfly, butterfly_bones, firefly, firefly_bones};
pub(crate) use rabbit::{rabbit, rabbit_bones};
pub(crate) use rat::{rat, rat_bones};
