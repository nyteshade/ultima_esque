//! Everything in `render` that needs no GPU: chunk coordinates and wrapping, the chunk mesh
//! against the world sampler, the horizon beyond the whole chunks, the threads that build meshes, the queue that hands them to the GPU a few a frame, the cache
//! that keeps them, the
//! figure's solids, mesh and joints, the camera and what it sees, overlay text, the ground
//! each shadow map covers, the weights of the glow's blurs, the parts of a frame that are
//! timed, and the water: its meshes, its painted textures' smaller copies, the rings and
//! bubbles of a frame, the figures of a world's sea, the floes as the picture reads
//! them against the floes the avatar stands on, the grain the ground is drawn with, and the
//! weather: where the cloud map is read, the drops round the eye, the bolt, the aurora and
//! the smoke.
//!
//! Each module is marked `#[cfg(test)]`, which is always true in this crate, so that Clippy's
//! `allow-unwrap-in-tests` and its siblings cover the helpers the tests call.

#[cfg(test)]
mod bloom_kernel;
#[cfg(test)]
mod box_distance;
#[cfg(test)]
mod camera;
#[cfg(test)]
mod chunk_builder;
#[cfg(test)]
mod chunk_cache;
#[cfg(test)]
mod chunk_grid;
#[cfg(test)]
mod chunk_mesh;
#[cfg(test)]
mod cloth_picture;
#[cfg(test)]
mod detail;
#[cfg(test)]
mod detail_index;
#[cfg(test)]
mod figure;
#[cfg(test)]
mod figure_joints;
#[cfg(test)]
mod floes;
#[cfg(test)]
mod frame_times;
#[cfg(test)]
mod gate_ovals;
#[cfg(test)]
mod grain;
#[cfg(test)]
mod grass_clumps;
#[cfg(test)]
mod grass_fade;
#[cfg(test)]
mod grass_patches;
#[cfg(test)]
mod grass_reach;
#[cfg(test)]
mod horizon;
#[cfg(test)]
mod life_skinning;
#[cfg(test)]
mod light_list;
#[cfg(test)]
mod lighting;
#[cfg(test)]
mod meridian;
#[cfg(test)]
mod mip_chain;
#[cfg(test)]
mod overlay;
#[cfg(test)]
mod person_cloak_arms;
#[cfg(test)]
mod person_cloak_fit;
#[cfg(test)]
mod person_cloth;
#[cfg(test)]
mod person_clothes;
#[cfg(test)]
mod person_garments;
#[cfg(test)]
mod person_player_fit;
#[cfg(test)]
mod person_sleeves;
#[cfg(test)]
mod sea_figures;
#[cfg(test)]
mod shadow_cascade;
#[cfg(test)]
mod surface_grain;
#[cfg(test)]
mod thing_levels;
#[cfg(test)]
mod upload_queue;
#[cfg(test)]
mod water_instances;
#[cfg(test)]
mod water_meshes;
#[cfg(test)]
mod weather;
