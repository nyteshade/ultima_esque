// What both of the living things' shaders read: each drawn thing's bones and its own
// dyes and pieces. Put ahead of life.wgsl and life_shadow.wgsl by shader_source.rs, with
// TAG_BITS, TAG_MASK and ACCENT_SLOT written ahead of it from life_gpu_vertex.rs and
// models::Dye (life_renderer.rs). The fields of LifeInstance must match life_instance.rs.

struct LifeInstance {
  first_bone: u32,
  pieces: u32,
  spare: vec2<u32>,
  // Linear red, green and blue of each dye slot, and how strongly what glows glows.
  dyes: array<vec4<f32>, 7>,
}

// Takes a point given from a bone's pivot to where it stands relative to the camera's
// place on the map, the space the frame's view_projection and a shadow map's to_clip take.
@group(1) @binding(0) var<storage, read> bones: array<mat4x4<f32>>;
@group(1) @binding(1) var<storage, read> instances: array<LifeInstance>;

// The byte of a vertex's tags that says one thing: the bone (0), the dye (1), the piece
// (2) or whether it glows (3).
fn tag(tags: u32, which: u32) -> u32 {
  return (tags >> (TAG_BITS * which)) & TAG_MASK;
}

// Whether the drawn thing has the piece a vertex belongs to: every one has piece 0.
fn has_piece(instance: u32, piece: u32) -> bool {
  return piece == 0u || (instances[instance].pieces & (1u << (piece - 1u))) != 0u;
}

// Where a part that is not shown is put: every corner of its triangles at one point, so
// they cover nothing and nothing is drawn.
const NOWHERE: vec4<f32> = vec4<f32>(0.0, 0.0, 0.0, 1.0);
