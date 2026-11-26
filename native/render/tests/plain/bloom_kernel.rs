//! The weights of the glow's blurs.

use render::BloomKernel;

#[test]
fn a_blur_weighs_to_one_and_reads_two_texels_with_each_lookup() {
  for radius in BloomKernel::RADII {
    let kernel = BloomKernel::of(radius);
    let total = kernel.center + 2.0 * kernel.pairs.iter().map(|pair| pair[1]).sum::<f64>();

    // A bell curve cut off just short of three deviations, sampled at whole texels, as
    // three.js does: it keeps all but about half a percent of its weight.
    assert!((total - 1.0).abs() < 0.01, "radius {radius} weighs {total}");
    assert!(kernel.pairs.len() <= BloomKernel::MOST_PAIRS);
    assert_eq!(kernel.pairs.len(), (radius as usize) / 2);

    for (pair, [out, _]) in (0_u32..).zip(&kernel.pairs) {
      // Each lookup lies between the two texels it stands for.
      let near = f64::from(pair * 2 + 1);

      assert!(*out >= near && *out <= near + 1.0, "radius {radius}: {out}");
    }
  }

  assert_eq!(
    BloomKernel::of(22).pairs.len(),
    BloomKernel::MOST_PAIRS,
    "the widest blur fills the shader's list"
  );
}

#[test]
fn the_sharpest_glow_counts_most_until_the_spread_turns_it_round() {
  let tight = BloomKernel::mix_weights(1.0, 0.0);
  let wide = BloomKernel::mix_weights(1.0, 1.0);
  let asked = BloomKernel::mix_weights(0.42, 0.5);

  assert_eq!(tight, [1.0, 0.8, 0.6, 0.4, 0.2]);

  for (weight, expected) in wide.iter().zip([0.2, 0.4, 0.6, 0.8, 1.0]) {
    assert!((weight - expected).abs() < 1e-12);
  }

  // Half way, every size counts the same: 0.6 of the strength.
  for weight in asked {
    assert!((weight - 0.42 * 0.6).abs() < 1e-12, "{weight}");
  }
}
