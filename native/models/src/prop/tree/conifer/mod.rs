//! The conifers: a balsam fir, a white spruce and a subalpine fir under snow. Each is a
//! straight tapering leader with a whorl of boughs for every year of its growth
//! ([`kind::Conifer`] says how the kind grows, [`bough::Bough`] is one bough with its
//! branchlets and needles), round a cone of shade.

mod bough;
mod build;
mod core;
mod fir;
mod frond;
mod kind;
mod needles;
mod needling;
mod snow;
mod snow_fir;
mod spruce;
mod stand_in;

pub(super) use build::build;
