// One blur of the glow along one line, across or down. whole_picture.wgsl is put ahead of
// this by shader_source.rs, and BLOOM_MOST_PAIRS by bloom_pass.rs. The fields must match
// BlurValues in bloom_pass.rs.

struct Blur {
  // xy: one texel of the picture being drawn along the line of the blur, in shares of the
  // picture. z: weight of the texel in the middle. w: how many pairs of lookups follow.
  line: vec4<f32>,
  // For each pair of lookups: x how far out it is, in texels; y its weight. zw are unused.
  pairs: array<vec4<f32>, BLOOM_MOST_PAIRS>,
}

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var blending: sampler;
@group(0) @binding(2) var<uniform> blur: Blur;

@fragment
fn fs_main(in: WholePicture) -> @location(0) vec4<f32> {
  var sum = textureSampleLevel(source, blending, in.at, 0.0).rgb * blur.line.z;

  for (var pair = 0; pair < i32(blur.line.w); pair++) {
    let out = blur.line.xy * blur.pairs[pair].x;

    sum += (textureSampleLevel(source, blending, in.at + out, 0.0).rgb
      + textureSampleLevel(source, blending, in.at - out, 0.0).rgb) * blur.pairs[pair].y;
  }

  return vec4<f32>(sum, 1.0);
}
