// Where a pose puts each joint of the figure. Put ahead of each of the figure's shaders by
// shader_source.rs. JOINT_COUNT is written ahead of this text from the length of
// rules::character::JOINTS (figure_renderer.rs).

struct Joints {
  // For each joint: takes a point in the joint's frame to where it stands relative to the
  // camera's place on the map, which is the space the frame's view_projection and a shadow
  // map's to_clip take on.
  to_world: array<mat4x4<f32>, JOINT_COUNT>,
}

@group(1) @binding(0) var<uniform> joints: Joints;
