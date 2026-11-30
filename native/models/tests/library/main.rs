//! Tests of the model library through its public API: the foundation first, then every
//! model at every level of detail.

// `#[cfg(test)]` is always true in a test crate; it is what lets the helpers in these
// modules use `unwrap`, `expect` and `panic!` under the workspace's clippy settings.
#[cfg(test)]
mod building_chimneys;
#[cfg(test)]
mod building_climbs;
#[cfg(test)]
mod building_door_placement;
#[cfg(test)]
mod building_doors;
#[cfg(test)]
mod building_fit;
#[cfg(test)]
mod building_plans;
#[cfg(test)]
mod building_roof;
#[cfg(test)]
mod building_rooms;
#[cfg(test)]
mod building_standing;
#[cfg(test)]
mod crown_outline;
#[cfg(test)]
mod dungeons;
#[cfg(test)]
mod eye_opening;
#[cfg(test)]
mod face;
#[cfg(test)]
mod families;
#[cfg(test)]
mod furniture;
#[cfg(test)]
mod furniture_flames;
#[cfg(test)]
mod furniture_pieces;
#[cfg(test)]
mod grain;
#[cfg(test)]
mod hair_models;
#[cfg(test)]
mod hand;
mod head;
#[cfg(test)]
mod hedge_colour;
#[cfg(test)]
mod hedge_light;
#[cfg(test)]
mod house_ways;
#[cfg(test)]
mod inside_size;
#[cfg(test)]
mod ladder;
#[cfg(test)]
mod landmarks;
#[cfg(test)]
mod level_colour;
#[cfg(test)]
mod level_outline;
#[cfg(test)]
mod life;
#[cfg(test)]
mod look;
#[cfg(test)]
mod person_body;
#[cfg(test)]
mod props_ground;
#[cfg(test)]
mod props_ground_rules;
#[cfg(test)]
mod props_trees;
#[cfg(test)]
mod quality;
#[cfg(test)]
mod shapes;
#[cfg(test)]
mod silhouette;
#[cfg(test)]
mod site_density;
#[cfg(test)]
mod site_ground;
#[cfg(test)]
mod site_layouts;
#[cfg(test)]
mod site_variety;
#[cfg(test)]
mod sites;
#[cfg(test)]
mod support;
#[cfg(test)]
mod sweep;
#[cfg(test)]
mod tree_crowns;
#[cfg(test)]
mod yard_sizes;
