// The grain that hides the steps between the colours a picture can store: without it a
// slow fade, such as the sky's at dusk, shows as bands. Put after srgb.wgsl and ahead of
// output.wgsl by shader_source.rs. The constants in capitals are written ahead of this text
// by dither.rs.

// The grain at a pixel, from half under to half over: the same each frame for the same
// pixel, and different enough from its neighbours' that no pattern shows (interleaved
// gradient noise). `pixel` is the pixel's place in the picture, in pixels.
fn grain(pixel: vec2<f32>) -> f32 {
  return fract(DITHER_SPREAD * fract(dot(pixel, DITHER_WEAVE))) - 0.5;
}

// `light`, a colour from black at 0 to white at 1, moved by the pixel's grain: by up to
// half of one step of the target, in the encoding the target stores, where its steps are
// even. A target that encodes to sRGB as it stores is given the light whose encoding has
// the grain in it.
fn dithered(light: vec3<f32>, pixel: vec2<f32>) -> vec3<f32> {
  let nudge = grain(pixel) * DITHER_STEP;

  if DITHER_IN_SRGB {
    return decoded(encoded(light) + nudge);
  }

  return light + nudge;
}
