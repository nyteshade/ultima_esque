//! One oval of a gate as its vertex buffer stores it.

use world::wrap::nearest_wrapped_delta;

use super::gate_oval::GateOval;
use crate::camera::Camera;
use crate::narrow::narrow;

/// One oval to draw, laid out exactly as the instance buffer stores it. The fields are the
/// attributes of `GateInput` in gates.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GateInstance {
  /// Middle of the oval relative to the camera's place on the map: meters east, meters
  /// above mean sea level, meters south.
  pub center: [f32; 3],
  /// Unit vector along the oval's width over the ground, as east and south.
  pub across: [f32; 2],
  /// What it adds to the picture, as linear red, green and blue.
  pub color: [f32; 3],
}

impl GateInstance {
  /// Where each field goes in the shader. Location 0 there is the oval mesh's corner.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![1 => Float32x3, 2 => Float32x2, 3 => Float32x3];

  /// The ovals of `gates`, two to a gate crossed at right angles, each at its copy nearest
  /// `camera` on a map `map_meters` wide and deep: the first lies in the plane of the
  /// stone's ring and the second square to it. A gate that adds no light is left out.
  #[must_use]
  pub fn shown(gates: &[GateOval], camera: &Camera, (width, depth): (f64, f64)) -> Vec<Self> {
    gates
      .iter()
      .filter(|gate| gate.color.iter().any(|&part| part > 0.0))
      .flat_map(|gate| {
        let [east, height, south] = gate.position;
        let center = [
          narrow(nearest_wrapped_delta(east, camera.east_meters, width)),
          narrow(height),
          narrow(nearest_wrapped_delta(south, camera.south_meters, depth)),
        ];
        // A ring unturned stands across the east-west line; a quarter turn carries its
        // south-facing front to face east, and so its width to run north-south.
        let (sin, cos) = gate.turn.sin_cos();
        let color = gate.color.map(narrow);

        [[cos, -sin], [sin, cos]].map(|across| Self {
          center,
          across: across.map(narrow),
          color,
        })
      })
      .collect()
  }
}
