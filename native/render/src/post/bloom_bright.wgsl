// The first step of the glow: keeps only what is bright enough to glow, at half the
// picture's size. whole_picture.wgsl is put ahead of this by shader_source.rs, and the
// constants in capitals by bloom_pass.rs (from rules::post and three.js's BloomNode.js).

// The lit picture.
@group(0) @binding(0) var picture: texture_2d<f32>;
// How much light each point keeps where surfaces crowd together, 0-1.
@group(0) @binding(1) var soft_shadow: texture_2d<f32>;
@group(0) @binding(2) var blending: sampler;

@fragment
fn fs_main(in: WholePicture) -> @location(0) vec4<f32> {
  let lit = textureSampleLevel(picture, blending, in.at, 0.0).rgb;
  let kept = textureSampleLevel(soft_shadow, blending, in.at, 0.0).r;
  let shaded = lit * (kept * OCCLUSION_SPAN + OCCLUSION_FLOOR);
  let brightness = dot(shaded, LUMINANCE);
  let glows = smoothstep(BLOOM_THRESHOLD, BLOOM_THRESHOLD + BLOOM_KNEE, brightness);

  return vec4<f32>(shaded * glows, 1.0);
}
