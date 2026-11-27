//! One corner of a mesh.

use super::surface::Surface;

/// One corner of a mesh, as a renderer would copy it into a vertex buffer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
  /// Where the corner is, in metres from the model's origin: x east, y up, z south.
  pub position: [f32; 3],
  /// Unit vector pointing out of the surface.
  pub normal: [f32; 3],
  /// Colour in linear light: red, green and blue, each 0–1 (a glow may exceed 1).
  pub color: [f32; 3],
  /// What the corner is made of.
  pub surface: Surface,
  /// How far the wind moves the corner, 0 (rooted) to 1 (free).
  pub wind: f32,
  /// The direction the part runs at this corner, one metre long: up a trunk, along a
  /// limb, a beam or a plank, so that bark's furrows and wood's grain can be laid along
  /// the part however it leans or lies. All zero where the part has no direction (a
  /// rock, a wall, a leaf): a renderer then lays the surface's grain by the model's own
  /// axes, as it does without this.
  pub along: [f32; 3],
}
