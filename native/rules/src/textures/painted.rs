//! Every texel of a square texture.

/// Paints a square texture `texels` wide and high, texel by texel, as `paintTexture` in
/// noise-textures.js does: rows from the top, each from the left, the texel in column `x`
/// of row `y` being `pixel(x / texels, y / texels)`. `N` is how many bytes one texel has.
#[must_use]
pub fn painted<const N: usize>(texels: u32, pixel: impl Fn(f64, f64) -> [u8; N]) -> Vec<u8> {
  let size = f64::from(texels);
  let mut bytes = Vec::new();

  for y in 0..texels {
    for x in 0..texels {
      bytes.extend(pixel(f64::from(x) / size, f64::from(y) / size));
    }
  }

  bytes
}
