//! One star as its vertex buffer stores it.

use rules::sky::Star;

use crate::narrow::narrow;

/// One star of the night sky, laid out exactly as the instance buffer stores it.
///
/// The browser version paints each star onto a picture of the whole sky and stretches that
/// picture over a sphere, so a star is a soft square a texel or two wide. Here each star is
/// drawn where that texel would be, as a soft dot of the same width and the same light, so
/// the sky reads the same without a 4096 by 2048 picture to hold.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct StarInstance {
  /// Unit vector from the eye toward the star: x east, y up, z south.
  direction: [f32; 3],
  /// Width of the star, in texels of the browser version's star picture.
  size: f32,
  /// Its linear colour times how strongly it is painted.
  light: [f32; 3],
  /// Unused, so that the next star starts on a four-float boundary.
  padding: f32,
}

impl StarInstance {
  /// Where each field goes in the shader. The location numbers must match `StarInput` in
  /// sky_stars.wgsl.
  pub(super) const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x3];

  /// The star as the GPU draws it.
  pub(super) fn of(star: &Star) -> Self {
    Self {
      direction: star.direction().map(narrow),
      size: narrow(star.size),
      light: star.color().map(|channel| narrow(channel * star.opacity)),
      padding: 0.0,
    }
  }
}
