//! A clump of `rules::grass` as the GPU stores it.

use rules::grass::{ClumpShape, NUMBERS_PER_CORNER};

use crate::narrow::narrow;

/// Corners of a triangle.
const CORNERS: usize = 3;

/// One corner of a clump, laid out exactly as the vertex buffer stores it: a `vec4`. Must
/// match `corner` of `VertexInput` in grass.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ClumpVertex {
  /// Where the corner is, in meters from the clump's root: x east, y up, z south.
  pub position: [f32; 3],
  /// How light it is: what the clump's tint is multiplied by there.
  pub light: f32,
}

impl ClumpVertex {
  /// Where the corner goes in the shader.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 1] =
    wgpu::vertex_attr_array![0 => Float32x4];
}

/// The corners of a triangle with the lowest first, so that two triangles over the same
/// three corners compare equal whichever way each is wound.
fn sorted(
  mut triangle: [[f64; NUMBERS_PER_CORNER]; CORNERS],
) -> [[f64; NUMBERS_PER_CORNER]; CORNERS] {
  triangle.sort_by(|a, b| {
    a.iter()
      .zip(b)
      .map(|(a, b)| a.total_cmp(b))
      .find(|order| order.is_ne())
      .unwrap_or(std::cmp::Ordering::Equal)
  });

  triangle
}

/// The triangles of `shape`, each once. The rule gives every triangle twice, once facing
/// each way, because the browser's renderer draws one face of a triangle; here both faces
/// of a triangle are drawn in one go (the pipeline leaves no face out), so the second of
/// each pair would only be drawn over the first, at twice the work.
#[must_use]
pub fn clump_vertices(shape: &ClumpShape) -> Vec<ClumpVertex> {
  let (places, _) = shape.positions.as_chunks::<NUMBERS_PER_CORNER>();
  let (lights, _) = shape.colors.as_chunks::<NUMBERS_PER_CORNER>();
  // A corner's three colours are one lightness, written three times.
  let corners: Vec<([f64; NUMBERS_PER_CORNER], f64)> = places
    .iter()
    .zip(lights)
    .map(|(place, [light, ..])| (*place, *light))
    .collect();
  let (triangles, _) = corners.as_chunks::<CORNERS>();
  let mut seen: Vec<[[f64; NUMBERS_PER_CORNER]; CORNERS]> = Vec::new();
  let mut vertices = Vec::new();

  for triangle in triangles {
    let places = sorted(triangle.map(|(place, _light)| place));

    if seen.contains(&places) {
      continue;
    }

    seen.push(places);
    vertices.extend(triangle.iter().map(|(place, light)| ClumpVertex {
      position: place.map(narrow),
      light: narrow(*light),
    }));
  }

  vertices
}
