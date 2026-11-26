//! The smaller copies of a texture, which keep a pattern from sparkling in the distance.

use crate::render_error::RenderError;

/// Each smaller copy is this many times smaller along a side than the one before.
const HALVING: u32 = 2;

/// How many texels of one copy make one texel of the next: a block two by two.
const BLOCK_TEXELS: u32 = HALVING * HALVING;

/// Every size of a square texture, from the whole of it down to a single texel: the texture
/// itself, then each copy half the side of the one before, every texel of a copy being the
/// mean of the block of four it stands for, rounded to the nearest byte (a half rounds up).
/// That is what a GPU makes when a browser asks it for a texture's mipmaps.
///
/// `side` is the texture's width and height, in texels, and `channels` how many bytes one
/// texel has; `texels` holds the rows from the first, each from the left. A side that is
/// not a power of two is halved while it is even and the list ends at the first odd one.
///
/// # Errors
///
/// [`RenderError::TextureBytes`] when `texels` is not `side * side * channels` bytes long.
pub fn mip_chain(side: u32, channels: usize, texels: &[u8]) -> Result<Vec<Vec<u8>>, RenderError> {
  let expected = side as usize * side as usize * channels;

  if texels.len() != expected {
    return Err(RenderError::TextureBytes {
      found: texels.len(),
      expected,
    });
  }

  let mut levels = vec![texels.to_vec()];
  let mut side = side as usize;

  while side > 1 && side.is_multiple_of(HALVING as usize) {
    let half = side / HALVING as usize;
    let mut smaller = Vec::with_capacity(half * half * channels);

    if let Some(larger) = levels.last() {
      for row in 0..half {
        for column in 0..half {
          for channel in 0..channels {
            // The four texels of the block: two on each of two rows.
            let total: u32 = [(0, 0), (1, 0), (0, 1), (1, 1)]
              .into_iter()
              .filter_map(|(across, down)| {
                let at =
                  ((row * HALVING as usize + down) * side + column * HALVING as usize + across)
                    * channels
                    + channel;

                larger.get(at).copied().map(u32::from)
              })
              .sum();
            let mean = (total + BLOCK_TEXELS / HALVING) / BLOCK_TEXELS;

            // The mean of four bytes is a byte.
            smaller.push(u8::try_from(mean).unwrap_or(u8::MAX));
          }
        }
      }
    }

    levels.push(smaller);
    side = half;
  }

  Ok(levels)
}
