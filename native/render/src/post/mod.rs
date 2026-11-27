//! The last steps of a frame, which turn the lit picture into what the screen shows. What
//! each does and how strongly is set by `rules::post`; the ways of doing them follow
//! three.js, which the browser version leaves them to.
//!
//! - `occlusion_pass.rs`, `occlusion_depth.wgsl` and `occlusion.wgsl`: `OcclusionPass`, soft
//!   shadow where surfaces crowd together, worked out from the picture's depth.
//! - `bloom_pass.rs`, `bloom_bright.wgsl`, `bloom_blur.wgsl` and `bloom_mix.wgsl`:
//!   `BloomPass`, the glow round what is very bright.
//! - `bloom_kernel.rs`: [`BloomKernel`], the weights one blur of the glow reads by.
//! - `bloom_targets.rs`: `BloomTargets`, the pictures the glow is worked out in.
//! - `output_pass.rs` and `output.wgsl`: `OutputPass`, which puts the three together,
//!   darkens the corners, applies the tone curve, fades the whole toward the veil and
//!   hides the steps of the target's colours.
//! - `veil.rs`: `veil_constants`, the dark a crossing between two gates fades through.
//! - `dither.rs` and `dither.wgsl`: `dither_constants`, the grain that hides those steps.
//! - `tone_curve.rs`: the figures of the ACES filmic tone curve.
//! - `post_texture.rs`: `post_texture`, `post_sampler` and the bind-group entries the
//!   passes share.
//! - `whole_picture.wgsl`: the one triangle every step here draws.

mod bloom_kernel;
mod bloom_pass;
mod bloom_targets;
mod dither;
mod occlusion_pass;
mod output_pass;
mod post_texture;
mod tone_curve;
mod veil;

pub use bloom_kernel::BloomKernel;
pub(crate) use bloom_pass::BloomPass;
pub(crate) use dither::noise_constants;
pub(crate) use occlusion_pass::OcclusionPass;
pub(crate) use output_pass::OutputPass;
pub(crate) use post_texture::scaled;
