//! The map the grass's grain, its slopes and the sand's grain are read from in one lookup.

use rules::textures::{GROUND_DETAIL_TEXELS, ground_detail_pixel, painted};

use super::sand_grain::{SAND_GRAIN_TEXELS, sand_grain_pixel};

/// Width and height of the map, in texels: the grass's grain's own.
pub const DETAIL_MAP_TEXELS: u32 = GROUND_DETAIL_TEXELS;

// The sand's grain shares the map's texels one for one, and is laid at the same size.
const _: () = assert!(SAND_GRAIN_TEXELS == DETAIL_MAP_TEXELS);

/// Bytes in one texel of the map: the grain, its slope across, its slope down, the sand.
pub const DETAIL_MAP_CHANNELS: usize = 4;

/// The byte that stands for no slope: the middle of a byte's range, so that a slope
/// either way has the same room.
pub const SLOPE_ZERO: u8 = 128;

/// How many steps of a byte one step of gray per texel of slope is stored as. The grain's
/// steepest slope is 9.5 steps of gray a texel (the test `the_steepest_slope_fits_its_byte`
/// measures it), and a byte has 127 steps either side of [`SLOPE_ZERO`]: 8 is the largest
/// power of two that keeps 9.5 inside them, and stores a slope to a sixteenth of a step
/// of gray.
pub const SLOPE_GAIN: f64 = 8.0;

/// A slope is taken between the texels either side, which are this many texels apart.
const SLOPE_SPAN_TEXELS: f64 = 2.0;

/// The byte a slope of the grain is stored as: how much lighter the texel `after` a texel
/// is than the one `before` it, per texel, times [`SLOPE_GAIN`], from [`SLOPE_ZERO`]. A
/// slope too steep for a byte stops at the byte's end.
#[must_use]
pub fn slope_byte(before: u8, after: u8) -> u8 {
  let slope = (f64::from(after) - f64::from(before)) / SLOPE_SPAN_TEXELS;
  let stored = (f64::from(SLOPE_ZERO) + slope * SLOPE_GAIN).round();

  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a whole number; the cast stops one outside a byte at the byte's nearer end"
  )]
  let byte = stored as u8;

  byte
}

/// The map, texel by texel, rows from the top as `painted` gives them, four bytes a texel:
///
/// 1. the grass's grain (`rules::textures::ground_detail_pixel`);
/// 2. how fast that grain lightens toward the next column, as [`slope_byte`] stores it;
/// 3. how fast it lightens toward the next row down;
/// 4. the sand's grain ([`sand_grain_pixel`]).
///
/// The slopes are what three.js's bump map finds by reading the grain twice more, a pixel
/// to the right and a pixel up (`dHdxy_fwd` in `BumpMapNode.js`). Kept beside the grain,
/// one lookup gives all three, and the smaller copies of the map hold the slopes of the
/// grain as it is seen from further off: the ground is most of every frame, and the two
/// further lookups were its largest cost. The two differ where the grain curves within one
/// pixel: three.js's is the difference over that pixel, this the slope at its middle. The
/// sand's grain rides in the fourth byte because it is laid at the same size, so a beach
/// or a desert costs no lookup of its own.
#[must_use]
pub fn detail_map() -> Vec<u8> {
  let side = DETAIL_MAP_TEXELS as usize;
  let grain = painted(DETAIL_MAP_TEXELS, |u, v| [ground_detail_pixel(u, v)]);
  let sand = painted(DETAIL_MAP_TEXELS, |u, v| [sand_grain_pixel(u, v)]);
  // The grain at a column and a row, each taken round the map's edge: the map repeats.
  let at = |column: usize, row: usize| {
    grain
      .get((row % side) * side + column % side)
      .copied()
      .unwrap_or(0)
  };
  let mut bytes = Vec::with_capacity(side * side * DETAIL_MAP_CHANNELS);

  for row in 0..side {
    for column in 0..side {
      bytes.extend([
        at(column, row),
        slope_byte(at(column + side - 1, row), at(column + 1, row)),
        slope_byte(at(column, row + side - 1), at(column, row + 1)),
        sand.get(row * side + column).copied().unwrap_or(0),
      ]);
    }
  }

  bytes
}
