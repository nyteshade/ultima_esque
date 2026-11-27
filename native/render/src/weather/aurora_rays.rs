//! The painted rays of one curtain of the aurora.

use rules::weather::{RAY_STOPS, RAY_TEXELS, ray_glows};

/// The largest value of a byte, which stands for a ray at its full brightness.
const BYTE_MAX: f64 = 255.0;

/// How bright a ray is `down` its length, 0 at the top to 1 at the bottom, as a share of
/// its own brightness: straight between the stops of [`RAY_STOPS`], as a canvas gradient
/// fades between its colour stops, and held at the first and last stop beyond them.
fn ray_share(down: f64) -> f64 {
  let mut share = RAY_STOPS.first().map_or(0.0, |[_, first]| *first);

  for pair in RAY_STOPS.windows(2) {
    if let [[from, from_share], [to, to_share]] = pair
      && down >= *from
    {
      let span = to - from;
      let along = if span > 0.0 {
        ((down - from) / span).min(1.0)
      } else {
        1.0
      };

      share = from_share + (to_share - from_share) * along;
    }
  }

  share
}

/// The curtain's picture, one byte a texel, `rules::weather::RAYS` texels across and `RAY_TEXELS` down, the
/// top row first: how much of the curtain's light shows there, 0 to 255. Each column is one
/// ray, as bright as `rules::weather::ray_glows` says, fading down its length by
/// [`RAY_STOPS`]: clear at the top, strongest low down, clear again at the very bottom.
/// Mirrors `createCurtainTexture` in aurora.js, which paints each ray as a one-pixel strip
/// of a vertical gradient; a texel takes the gradient at its own middle.
#[must_use]
pub fn aurora_ray_texels() -> Vec<u8> {
  let glows = ray_glows();
  let rows = f64::from(RAY_TEXELS);
  let mut texels = Vec::with_capacity(glows.len() * RAY_TEXELS as usize);

  for row in 0..RAY_TEXELS {
    let share = ray_share((f64::from(row) + 0.5) / rows);

    texels.extend(glows.iter().map(|glow| {
      let byte = (share * glow * BYTE_MAX).round().clamp(0.0, BYTE_MAX);

      #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole number from 0 to 255, by the clamp above"
      )]
      let byte = byte as u8;

      byte
    }));
  }

  texels
}
