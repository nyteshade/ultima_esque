//! Value noise that repeats exactly at the map's edges. Mirrors `shared/noise.mjs`.

use crate::js_number::{TWO_POW_32, max, min, to_int32};
use crate::rng::hash_ints;
use crate::wrap::wrap_index;

/// First figure of the smoothing curve `t * t * (3 - 2 * t)` (Hermite). Same value as
/// the `3` in `valueNoise` and `smoothstep` in noise.mjs.
const HERMITE_A: f64 = 3.0;

/// Second figure of the smoothing curve. Same value as the `2` in noise.mjs.
const HERMITE_B: f64 = 2.0;

/// Each octave's seed is this much past the last, so octaves do not repeat each other.
/// Same value as `seed + octave * 101` in noise.mjs.
const OCTAVE_SEED_STEP: f64 = 101.0;

/// Each octave has half the strength of the one before. Same value as
/// `amplitude *= 0.5` in noise.mjs.
const OCTAVE_GAIN: f64 = 0.5;

/// Each octave has twice the detail of the one before. Same value as `frequency *= 2`
/// in noise.mjs.
const OCTAVE_LACUNARITY: f64 = 2.0;

/// A sample in `[0, 1)` times this, less one, is a sample in `[-1, 1)`. Same value as
/// `sample * 2 - 1` in noise.mjs.
const SIGNED_SPAN: f64 = 2.0;

/// One lattice value in `[0, 1)`: the hash divided by 2^32, as in noise.mjs.
fn lattice(x: f64, y: f64, seed: f64) -> f64 {
  f64::from(hash_ints(&[to_int32(x), to_int32(y), to_int32(seed)])) / TWO_POW_32
}

/// Value noise on an integer lattice that repeats every `period` lattice cells. A value
/// in `[0, 1)`. `period` must be a positive whole number.
pub fn value_noise(x: f64, y: f64, period: f64, seed: f64) -> f64 {
  let x0 = x.floor();
  let y0 = y.floor();
  let fx = x - x0;
  let fy = y - y0;
  let sx = fx * fx * (HERMITE_A - HERMITE_B * fx);
  let sy = fy * fy * (HERMITE_A - HERMITE_B * fy);
  let xa = wrap_index(x0, period);
  let xb = wrap_index(x0 + 1.0, period);
  let ya = wrap_index(y0, period);
  let yb = wrap_index(y0 + 1.0, period);
  let v00 = lattice(xa, ya, seed);
  let v10 = lattice(xb, ya, seed);
  let v01 = lattice(xa, yb, seed);
  let v11 = lattice(xb, yb, seed);
  let top = v00 + (v10 - v00) * sx;
  let bottom = v01 + (v11 - v01) * sx;

  top + (bottom - top) * sy
}

/// Fractal noise that repeats exactly once per map. A value in `[-1, 1]`.
///
/// `u` and `v` are positions across and down the map, where 1 is one whole map. `cycles`
/// is the lattice cells across the map for the first octave, a whole number. With no
/// octaves to sum there is no noise, and the answer is 0, the middle of the range, as in
/// noise.mjs.
pub fn fbm(u: f64, v: f64, cycles: f64, octaves: u32, seed: f64) -> f64 {
  if octaves == 0 {
    return 0.0;
  }

  let mut amplitude = 1.0;
  let mut frequency = cycles;
  let mut sum = 0.0;
  let mut total = 0.0;

  for octave in 0..octaves {
    let octave_seed = seed + f64::from(octave) * OCTAVE_SEED_STEP;
    let sample = value_noise(u * frequency, v * frequency, frequency, octave_seed);

    sum += amplitude * (sample * SIGNED_SPAN - 1.0);
    total += amplitude;
    amplitude *= OCTAVE_GAIN;
    frequency *= OCTAVE_LACUNARITY;
  }

  sum / total
}

/// Smooth Hermite step between two edges: 0 at `edge0`, 1 at `edge1`.
///
/// Where the two edges coincide there is no slope to smooth and the answer is a plain
/// step: 0 below the edge, 1 on it and above, as GLSL's `step` gives and as noise.mjs
/// does. NaN when `x` is not a number.
pub fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
  if edge0 == edge1 {
    return if x < edge0 {
      0.0
    } else if x >= edge0 {
      1.0
    } else {
      f64::NAN
    };
  }

  let t = min(1.0, max(0.0, (x - edge0) / (edge1 - edge0)));

  t * t * (HERMITE_A - HERMITE_B * t)
}
