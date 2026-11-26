//! Standing a landmark's things on its ground: the fitter, and what it lays and builds.
//!
//! - `site_fitter.rs`: [`SiteFitter`], which stands buildings, yard things and
//!   monuments, each only where the ground takes it.
//! - `paving.rs`: laying a paved way in slabs tipped to their ground.
//! - `wall.rs`: building a wall in stretches that step down a slope.

mod paving;
mod site_fitter;
mod wall;

pub(super) use site_fitter::SiteFitter;
