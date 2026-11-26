//! Tests of the model library through its public API: the foundation first, then every
//! model at every level of detail.

// `#[cfg(test)]` is always true in a test crate; it is what lets the helpers in these
// modules use `unwrap`, `expect` and `panic!` under the workspace's clippy settings.
#[cfg(test)]
mod building_fit;
#[cfg(test)]
mod building_plans;
#[cfg(test)]
mod dungeons;
#[cfg(test)]
mod furniture;
#[cfg(test)]
mod landmarks;
#[cfg(test)]
mod props_ground;
#[cfg(test)]
mod props_trees;
#[cfg(test)]
mod shapes;
#[cfg(test)]
mod sites;
#[cfg(test)]
mod support;
#[cfg(test)]
mod sweep;
