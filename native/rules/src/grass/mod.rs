//! Where grass, flowers and crops grow, how thick, and how the wind moves them. Mirrors the
//! rules in `renderer/grass/`, one rule to a file.
//!
//! - `grass_cover.rs`: [`GrassCover`], what grows in one cell of ground cover.
//! - `cover_kind.rs`: [`CoverKind`] and [`COVER_KINDS`], grass, wildflowers and crops.
//! - `cell_cover.rs`: [`CellCover`], one cell's clumps, and [`cover_bounds`], the sphere
//!   that holds them.
//! - `grass_cell.rs`: [`GrassCell`], the size of one cell on a map, fitted so that the
//!   cells repeat with it.
//! - `grass_cells.rs`: [`GrassCells`], which cells are kept as the focus moves.
//! - `grass_sway.rs`: the figures of the fade, the sway and the tread, which the shader
//!   uses, and each step as a plain function.
//! - `clump_shape.rs`: [`ClumpShape`], the corners of one clump.
//! - `blade_clump.rs`: [`blade_clump_shape`], the clump of blades every clump of grass is a
//!   copy of.
//! - `flower_clump.rs`: [`flower_clump_shape`], the stand every stand of flowers is a copy
//!   of.

mod blade_clump;
mod cell_cover;
mod clump_shape;
mod cover_kind;
mod flower_clump;
mod grass_cell;
mod grass_cells;
mod grass_cover;
mod grass_sway;

pub use blade_clump::{BLADE_HEIGHT, BLADE_SEED, BLADE_WIDTH, BLADES, blade_clump_shape};
pub use cell_cover::{
  BOUNDS_SHARE, CELL, CellCover, CoverBounds, CoverClump, TALLEST, cover_bounds,
};
pub use clump_shape::{ClumpShape, NUMBERS_PER_CORNER};
pub use cover_kind::{COVER_KINDS, CoverKind};
pub use flower_clump::{FLOWER_SEED, FLOWERS, flower_clump_shape};
pub use grass_cell::GrassCell;
pub use grass_cells::{
  BUILDS_PER_FRAME, CellPlace, CellsStep, FILL_MARGIN_CELLS, GrassCells, KEEP_MARGIN_CELLS, RADIUS,
};
pub use grass_cover::{FRESH, GREEN_CROP, GrassCover, PETALS, RIPE_CROP};
pub use grass_sway::{
  FADE_FROM, GUST_IN_STILL_AIR, GUST_PER_WIND, GUST_REACH, QUICK_GUST, SLOW_GUST, SLOW_GUST_SHARE,
  TREAD_EDGE, TREAD_PRESS, TREAD_PUSH, WIND_LEAN, blade_bend, grass_fade, grass_gust, grass_push,
  grass_sway, grass_tread,
};
