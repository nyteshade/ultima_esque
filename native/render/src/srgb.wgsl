// The sRGB curve, which an 8-bit picture stores light by: finer steps in the dark, where
// the eye tells them apart. Put ahead of a shader that needs either way through it by
// shader_source.rs. The constants in capitals are written ahead of this text by srgb.rs
// from rules::color.

// Linear light of an sRGB-encoded colour: `SRGBToLinear` of three.js, channel by channel.
fn decoded(encoded: vec3<f32>) -> vec3<f32> {
  let straight = encoded * SRGB_LINEAR_SLOPE;
  let curved = pow(encoded * SRGB_CURVE_SCALE + SRGB_CURVE_OFFSET, vec3<f32>(SRGB_CURVE_EXPONENT));

  return select(curved, straight, encoded < vec3<f32>(SRGB_LINEAR_END));
}

// The sRGB encoding of linear light, channel by channel: `decoded` the other way round, and
// what a target of an sRGB format does to a colour as it is stored.
fn encoded(light: vec3<f32>) -> vec3<f32> {
  let straight = light / SRGB_LINEAR_SLOPE;
  let curved = (pow(light, vec3<f32>(1.0 / SRGB_CURVE_EXPONENT)) - SRGB_CURVE_OFFSET)
    / SRGB_CURVE_SCALE;

  // The straight part ends where it meets the curve: at the light its end decodes to.
  return select(curved, straight, light < vec3<f32>(SRGB_LINEAR_END * SRGB_LINEAR_SLOPE));
}
