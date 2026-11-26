//! The turns to try when the way straight ahead is blocked.

/// Turns to try, each as its cosine and sine, when the way straight ahead is blocked:
/// half a radian, one and 1.4 either side. Same values as `SIDESTEPS` in collision.js,
/// which computes them with `Math.cos` and `Math.sin`.
///
/// They are written out, to the digits V8 gives, because a cosine is not promised to be
/// the same to the last place on every platform (guideline rule 23) and a step that is
/// turned aside is then a different step. `collision.json` carries V8's six pairs and the
/// tests hold this table to them bit for bit.
pub const SIDESTEPS: [[f64; 2]; 6] = [
  [0.877_582_561_890_372_8, 0.479_425_538_604_203],
  [0.877_582_561_890_372_8, -0.479_425_538_604_203],
  [0.540_302_305_868_139_8, 0.841_470_984_807_896_5],
  [0.540_302_305_868_139_8, -0.841_470_984_807_896_5],
  [0.169_967_142_900_241_04, 0.985_449_729_988_460_1],
  [0.169_967_142_900_241_04, -0.985_449_729_988_460_1],
];
