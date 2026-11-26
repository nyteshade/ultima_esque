// The last step of the glow: its five sizes added together, each at its own strength.
// whole_picture.wgsl is put ahead of this by shader_source.rs, and BLOOM_WEIGHTS by
// bloom_pass.rs (from BloomKernel::mix_weights).

@group(0) @binding(0) var sharpest: texture_2d<f32>;
@group(0) @binding(1) var sharp: texture_2d<f32>;
@group(0) @binding(2) var middling: texture_2d<f32>;
@group(0) @binding(3) var wide: texture_2d<f32>;
@group(0) @binding(4) var widest: texture_2d<f32>;
@group(0) @binding(5) var blending: sampler;

@fragment
fn fs_main(in: WholePicture) -> @location(0) vec4<f32> {
  let sum = textureSampleLevel(sharpest, blending, in.at, 0.0).rgb * BLOOM_WEIGHTS[0]
    + textureSampleLevel(sharp, blending, in.at, 0.0).rgb * BLOOM_WEIGHTS[1]
    + textureSampleLevel(middling, blending, in.at, 0.0).rgb * BLOOM_WEIGHTS[2]
    + textureSampleLevel(wide, blending, in.at, 0.0).rgb * BLOOM_WEIGHTS[3]
    + textureSampleLevel(widest, blending, in.at, 0.0).rgb * BLOOM_WEIGHTS[4];

  return vec4<f32>(sum, 1.0);
}
