// The picture as the screen shows it: soft shadow laid on the lit picture, the glow added,
// the corners darkened, the whole brought down onto the screen by the ACES filmic tone
// curve, faded toward the veil while a gate is crossed, and the steps of the screen's
// colours hidden by a grain. whole_picture.wgsl,
// srgb.wgsl and dither.wgsl are put ahead of this by shader_source.rs, and the constants in
// capitals by output_pass.rs (from rules::post, tone_curve.rs, veil.rs and dither.rs).

// The lit picture.
@group(0) @binding(0) var picture: texture_2d<f32>;
// How much light each point keeps where surfaces crowd together, 0-1.
@group(0) @binding(1) var soft_shadow: texture_2d<f32>;
// The glow round what is very bright.
@group(0) @binding(2) var glow: texture_2d<f32>;
@group(0) @binding(3) var blending: sampler;

// What changes from frame to frame. The field must match `OutputValues` in output_pass.rs.
struct Output {
  // x: how far the picture is faded to the veil, 0 clear to 1 dark. yzw are unused.
  veil: vec4<f32>,
}

@group(0) @binding(4) var<uniform> output: Output;

// `light`, a colour from black at 0 to white at 1, seen through the veil a crossing
// between two gates draws over the picture. The veil is laid on in the sRGB encoding, as
// the browser lays a page's layers over one another, so a fade half-way looks as it does
// there.
fn veiled(light: vec3<f32>) -> vec3<f32> {
  if output.veil.x <= 0.0 {
    return light;
  }

  return decoded(mix(encoded(light), VEIL_COLOR, saturate(output.veil.x)));
}

// The curve itself, channel by channel: `RRTAndODTFit` of three.js.
fn fitted(color: vec3<f32>) -> vec3<f32> {
  let numerator = color * (color + TONE_NUMERATOR_ADD) - TONE_NUMERATOR_LESS;
  let denominator = color * (TONE_DENOMINATOR_SCALE * color + TONE_DENOMINATOR_ADD)
    + TONE_DENOMINATOR_MORE;

  return numerator / denominator;
}

// `acesFilmicToneMapping` of three.js. TONE_EXPOSURE already holds its division by 0.6.
fn tone_mapped(color: vec3<f32>) -> vec3<f32> {
  // The matrices are given by rows; a WGSL matrix is built from columns.
  let to_curve = transpose(mat3x3<f32>(TONE_INPUT_ROW_A, TONE_INPUT_ROW_B, TONE_INPUT_ROW_C));
  let from_curve = transpose(mat3x3<f32>(TONE_OUTPUT_ROW_A, TONE_OUTPUT_ROW_B, TONE_OUTPUT_ROW_C));

  return saturate(from_curve * fitted(to_curve * (color * TONE_EXPOSURE)));
}

@fragment
fn fs_main(in: WholePicture) -> @location(0) vec4<f32> {
  let lit = textureSampleLevel(picture, blending, in.at, 0.0).rgb;
  let kept = textureSampleLevel(soft_shadow, blending, in.at, 0.0).r;
  let shaded = lit * (kept * OCCLUSION_SPAN + OCCLUSION_FLOOR);
  let glowing = shaded + textureSampleLevel(glow, blending, in.at, 0.0).rgb;
  // A lens gathers a little less light toward its corners.
  let from_middle = length(in.at - 0.5);
  let corners = 1.0 - smoothstep(VIGNETTE_FROM, VIGNETTE_FULL, from_middle) * VIGNETTE_STRENGTH;

  return vec4<f32>(
    dithered(veiled(tone_mapped(glowing * corners)), in.clip_position.xy),
    1.0,
  );
}
