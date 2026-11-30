//! The map the grass's grain, its slopes and the sand's grain are read from in one lookup.

use rules::textures::{ground_detail_pixel, painted};

use super::sand_grain::sand_grain_pixel;

/// Width and height of the map, in texels, and of the rock's and the soil's grains as they
/// are drawn: 1024 across a repeat of 6.4 m, about 6 mm a texel. The browser version paints
/// its grains 256 across (`GROUND_DETAIL_TEXELS` and its kin, which the tests hold these
/// painters to); each painter is a rule of where a point lies, so painted four times as
/// finely it is the same grain, sharper. At 256, 2.5 cm a texel, the ground a meter or
/// two before a walker's feet showed every texel as a soft square, and its litter and
/// clods as blocks.
pub const DETAIL_MAP_TEXELS: u32 = 1024;

/// Bytes in one texel of the map: the grain, its slope across, its slope down, the sand.
pub const DETAIL_MAP_CHANNELS: usize = 4;

/// The byte that stands for no slope: the middle of a byte's range, so that a slope
/// either way has the same room.
pub const SLOPE_ZERO: u8 = 128;

/// How many steps of a byte one step of gray per texel of slope is stored as. Painted
/// [`DETAIL_MAP_TEXELS`] across, the grain's steepest slope is 3 steps of gray a texel (the
/// test `the_steepest_slope_fits_its_byte` measures it), and a byte has 127 steps either
/// side of [`SLOPE_ZERO`]: 32 is the largest power of two that keeps 3 inside them (96),
/// and stores a slope to a sixty-fourth of a step of gray. (Painted 256 across, as the
/// browser version paints it, the steepest was 9.5 and the gain 8.)
pub const SLOPE_GAIN: f64 = 32.0;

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
  // The two grains are painted side by side, each on a thread of its own: a million texels
  // of noise each.
  let (grain, sand) = std::thread::scope(|scope| {
    let sand = scope.spawn(|| painted(DETAIL_MAP_TEXELS, |u, v| [sand_grain_pixel(u, v)]));
    let grain = painted(DETAIL_MAP_TEXELS, |u, v| [ground_detail_pixel(u, v)]);

    (grain, sand.join().unwrap_or_default())
  });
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
