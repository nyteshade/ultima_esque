//! One clump of a cell, as the GPU stores it.

use rules::grass::CoverClump;

use crate::narrow::narrow;

/// One clump of grass, stand of flowers or tuft of crop, laid out exactly as the instance
/// buffer stores it: three `vec4`s. Must match the instance fields of `VertexInput` in
/// grass.wgsl.
///
/// A clump is placed from its own cell's corner, and the cell is named by its number, so
/// that a cell's clumps are worked out once and never again however the camera moves: the
/// shader finds the cell's corner from the camera's own cell (`GrassValues`).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CoverInstance {
  /// Its root: meters east of the cell's corner, above sea level, and south of the cell's
  /// corner.
  pub root: [f32; 3],
  /// How large it is drawn, 1 for the clump's own size.
  pub scale: f32,
  /// Red, green and blue in linear light, which the clump's own lightness is multiplied
  /// by.
  pub tint: [f32; 3],
  /// Its turn among the clumps of its kind in its cell to go as the cover thins: from 0,
  /// the last to go, up to but not reaching 1 (`clump_fade`).
  pub rank: f32,
  /// The cosine and the sine of the angle it is turned by.
  pub turn: [f32; 2],
  /// Its cell's column and row within the map: whole numbers, which a float holds exactly
  /// far past the number of cells any map has.
  pub cell: [f32; 2],
}

impl CoverInstance {
  /// Where each field goes in the shader, after the corner's own location.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4, 3 => Float32x4];

  /// The clump as the GPU stores it: `clump` of the cell whose column and row within the
  /// map are `cell`, with its `rank` among the cell's clumps of its kind.
  #[must_use]
  pub fn of(clump: &CoverClump, cell: [f64; 2], rank: f64) -> Self {
    Self {
      root: clump.root.map(narrow),
      scale: narrow(clump.scale),
      tint: clump.tint.map(narrow),
      rank: narrow(rank),
      turn: [narrow(clump.turn.cos()), narrow(clump.turn.sin())],
      cell: cell.map(narrow),
    }
  }
}
