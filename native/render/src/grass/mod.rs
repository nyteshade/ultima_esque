//! Ground cover: grass, wildflowers and crops, drawn round the avatar as copies of two
//! small clumps. What grows where, how thick and what colour is `rules::grass`; this folder
//! builds a cell's clumps on other threads, keeps them on the GPU and draws them.
//!
//! - `grass_focus.rs`: [`GrassFocus`], where ground cover grows round in one frame.
//! - `clump_fade.rs`: [`cover_fade`], [`clump_fade`], [`kept_share`] and [`widening`], how
//!   the cover thins and fades with distance from its focus. No GPU.
//! - `grass_tier.rs`: [`GrassTier`] and [`PatchKey`], the two sizes of patch the cover is
//!   kept in: the rule's cells near the focus, and blocks of cells for the far field.
//! - `far_blocks.rs`: [`FarBlocks`], which blocks of the far field are kept. No GPU.
//! - `blade_pixels.rs`: [`blade_pixels`] and [`seen_share`], how a clump goes when its
//!   blades are too narrow on screen to show. No GPU.
//! - `clump_overhang.rs`: [`clump_overhang`], how far a clump reaches beyond its root. No GPU.
//! - `clump_vertex.rs`: [`ClumpVertex`] and [`clump_vertices`], a clump of `rules::grass`
//!   as the GPU stores it.
//! - `cover_instance.rs`: [`CoverInstance`], one clump of a cell as the GPU stores it.
//! - `built_cell.rs`: [`BuiltCell`], everything one patch grows, ready for the GPU. No GPU.
//! - `cell_builder.rs`: [`CellBuilder`], the threads that build patches. No GPU.
//! - `cell_share.rs`: [`CellSight`] and [`cell_share`], how much of a patch's clumps a
//!   frame can show at most. No GPU.
//! - `grass_constants.rs`: the figures the shader reads.
//! - `grass_renderer/` and `grass.wgsl`: `GrassRenderer`, the cells on the GPU, drawn into
//!   the picture.

mod blade_pixels;
mod built_cell;
mod cell_builder;
mod cell_share;
mod clump_fade;
mod clump_overhang;
mod clump_vertex;
mod cover_instance;
mod far_blocks;
mod grass_constants;
mod grass_focus;
mod grass_renderer;
mod grass_tier;

pub use blade_pixels::{
  GONE_BELOW_BLADE_PIXELS, WHOLE_FROM_BLADE_PIXELS, blade_pixels, seen_share,
};
pub use built_cell::{BuiltCell, CellKey};
pub use cell_builder::CellBuilder;
pub use cell_share::{CellSight, cell_share};
pub use clump_fade::{
  FAR_KEPT, FAR_REACH_RADII, THIN_SHARE, clump_fade, cover_fade, kept_share, widening,
};
pub use clump_overhang::clump_overhang;
pub use clump_vertex::{ClumpVertex, clump_vertices};
pub use cover_instance::CoverInstance;
pub use far_blocks::{BlocksStep, FarBlocks};
pub use grass_focus::GrassFocus;
pub(crate) use grass_renderer::{GrassRenderer, GrassView};
pub use grass_tier::{GrassTier, PatchKey};
