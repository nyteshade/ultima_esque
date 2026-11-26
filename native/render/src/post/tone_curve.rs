//! The figures of the tone curve, which brings light brighter than a screen can show down
//! onto it.

use rules::post::EXPOSURE;

use crate::narrow::narrow;
use crate::shader_source::WgslConstant;

/// Takes linear sRGB to the colours the curve is fitted in. Same values, row by row, as
/// `ACESInputMat` in `acesFilmicToneMapping` of three.js (`ToneMappingFunctions.js`).
const INPUT_ROWS: [[f32; 3]; 3] = [
  [0.59719, 0.35458, 0.04823],
  [0.07600, 0.90834, 0.01566],
  [0.02840, 0.13383, 0.83777],
];

/// Takes the curve's colours back to linear sRGB. Same values, row by row, as
/// `ACESOutputMat` in three.js.
const OUTPUT_ROWS: [[f32; 3]; 3] = [
  [1.60475, -0.53108, -0.07367],
  [-0.10208, 1.10813, -0.00605],
  [-0.00327, -0.07276, 1.07602],
];

/// The curve itself, a ratio of two quadratics: the two figures of its numerator, then the
/// three of its denominator. Same values as `RRTAndODTFit` in three.js.
const FIT: [f32; 5] = [0.024_578_6, 0.000_090_537, 0.983_729, 0.432_951, 0.238_081];

/// three.js divides the exposed colour by this before the curve, so that an exposure of 1
/// leaves a mid grey where its other tone curves leave it. Same value as the `0.6` in
/// `acesFilmicToneMapping`.
const EXPOSURE_DIVISOR: f32 = 0.6;

/// The ACES filmic tone curve as output.wgsl reads it: the exposure `rules::post` sets and
/// three.js's figures, as WGSL `const` lines.
pub(super) fn tone_curve_constants() -> Vec<WgslConstant> {
  let [input_a, input_b, input_c] = INPUT_ROWS;
  let [output_a, output_b, output_c] = OUTPUT_ROWS;
  let [
    numerator_add,
    numerator_less,
    denominator_scale,
    denominator_add,
    denominator_more,
  ] = FIT;

  vec![
    WgslConstant::F32("TONE_EXPOSURE", narrow(EXPOSURE) / EXPOSURE_DIVISOR),
    WgslConstant::Vec3("TONE_INPUT_ROW_A", input_a),
    WgslConstant::Vec3("TONE_INPUT_ROW_B", input_b),
    WgslConstant::Vec3("TONE_INPUT_ROW_C", input_c),
    WgslConstant::Vec3("TONE_OUTPUT_ROW_A", output_a),
    WgslConstant::Vec3("TONE_OUTPUT_ROW_B", output_b),
    WgslConstant::Vec3("TONE_OUTPUT_ROW_C", output_c),
    WgslConstant::F32("TONE_NUMERATOR_ADD", numerator_add),
    WgslConstant::F32("TONE_NUMERATOR_LESS", numerator_less),
    WgslConstant::F32("TONE_DENOMINATOR_SCALE", denominator_scale),
    WgslConstant::F32("TONE_DENOMINATOR_ADD", denominator_add),
    WgslConstant::F32("TONE_DENOMINATOR_MORE", denominator_more),
  ]
}
