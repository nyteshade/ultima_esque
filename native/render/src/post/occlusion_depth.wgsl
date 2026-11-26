// The first step of soft shadow: how far ahead of the camera the surface at each point is,
// in meters, at half the picture's size and one value a point. The step after it looks at
// two dozen places round every point; reading them from this small picture instead of from
// the picture's own depth, which holds four samples a pixel at full size, is what keeps
// that step inside a frame.
// scene/frame.wgsl and whole_picture.wgsl are put ahead of this by shader_source.rs.

// The picture's depth, several samples a pixel; the first sample of each is read.
@group(1) @binding(0) var depth: texture_depth_multisampled_2d;

@fragment
fn fs_main(in: WholePicture) -> @location(0) vec4<f32> {
  let full = vec2<i32>(textureDimensions(depth));
  let small = vec2<i32>(frame.viewport.zw);
  // The pixel of the picture that lies under the middle of this small picture's pixel, in
  // whole numbers: pixel `p` of `small` has its middle at `(p + 0.5) / small` of the way
  // across, which is pixel `floor((2p + 1) * full / (2 * small))` of `full`. Worked out from
  // an interpolated position instead, the product lands a hair under a whole number on some
  // rows and columns and rounds down to the pixel before: those rows then hold a distance
  // from one row higher than their neighbours do, which the next step reads as a crease
  // and shades as a dark line.
  let own = vec2<i32>(in.clip_position.xy);
  let pixel = clamp((own * 2 + 1) * full / (small * 2), vec2<i32>(0), full - 1);
  let stored = textureLoad(depth, pixel, 0);

  // Depth runs from 1 at the nearest distance drawn to 0 at infinity, where there is only
  // sky: that is written as 0 meters, which no surface is at.
  return vec4<f32>(select(0.0, frame.lens.z / stored, stored > 0.0));
}
