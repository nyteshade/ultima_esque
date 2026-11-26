//! The weights one blur of the glow reads by.

/// One over the square root of two pi, as three.js writes it. Same value as the `0.39894`
/// in `_getSeparableBlurMaterial` of `BloomNode.js`.
const GAUSSIAN_SCALE: f64 = 0.39894;

/// A blur reaches this many times as far as its bell curve's standard deviation. Same value
/// as `kernelRadius / 3` in `BloomNode.js`.
const RADIUS_PER_DEVIATION: f64 = 3.0;

/// The weights of a blur along one line: a bell curve cut off at its radius, read with half
/// as many lookups as it has texels by placing each lookup between two texels and letting
/// the GPU blend them. Mirrors `_getSeparableBlurMaterial` in three.js's `BloomNode.js`.
#[derive(Debug, Clone, PartialEq)]
pub struct BloomKernel {
  /// Weight of the texel in the middle.
  pub center: f64,
  /// For each pair of lookups, one either side of the middle: how far out it is, in texels,
  /// and its weight.
  pub pairs: Vec<[f64; 2]>,
}

impl BloomKernel {
  /// How far the blur of each of the five sizes of the glow reaches, in texels of its own
  /// picture. Same values as `kernelSizeArray` in `BloomNode.js`.
  pub const RADII: [u32; 5] = [6, 10, 14, 18, 22];

  /// The most pairs any of the five blurs has: the widest reaches 22 texels, which is one
  /// middle texel and 21 others read two at a time, the last on its own.
  pub const MOST_PAIRS: usize = 11;

  /// How strongly each size is added in before the spread is taken into account, the
  /// sharpest first. Same values as `bloomFactors` in `BloomNode.js`.
  const FACTORS: [f64; 5] = [1.0, 0.8, 0.6, 0.4, 0.2];

  /// A factor and its mirror add up to this. Same value as the `1.2` in `lerpBloomFactor`.
  const MIRROR_SUM: f64 = 1.2;

  /// The blur that reaches `radius` texels.
  #[must_use]
  pub fn of(radius: u32) -> Self {
    let deviation = f64::from(radius) / RADIUS_PER_DEVIATION;
    let weight = |texel: u32| {
      let out = f64::from(texel);

      GAUSSIAN_SCALE * (-0.5 * out * out / (deviation * deviation)).exp() / deviation
    };

    Self {
      center: weight(0),
      pairs: (1..radius)
        .step_by(2)
        .map(|near| {
          let far = near + 1;
          let near_weight = weight(near);
          let far_weight = if far < radius { weight(far) } else { 0.0 };
          let both = near_weight + far_weight;

          [
            (f64::from(near) * near_weight + f64::from(far) * far_weight) / both,
            both,
          ]
        })
        .collect(),
    }
  }

  /// How strongly each of the five sizes is added into the glow, the sharpest first, for a
  /// glow of `strength` that spreads `radius` (0–1): at 0 the sharpest counts most, at 1
  /// the widest. Mirrors `lerpBloomFactor` and the sum that follows it in `BloomNode.js`.
  #[must_use]
  pub fn mix_weights(strength: f64, radius: f64) -> [f64; 5] {
    Self::FACTORS.map(|factor| {
      let mirror = Self::MIRROR_SUM - factor;

      (factor + (mirror - factor) * radius) * strength
    })
  }
}
