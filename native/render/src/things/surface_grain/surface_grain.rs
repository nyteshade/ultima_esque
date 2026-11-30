//! The grain of every surface, as pictures the GPU reads.

use models::Surface;
use rules::textures::ground_detail_pixel;

use super::atlas_patterns::{bark, leaf, masonry, planks, stone, wood};
use super::more_patterns::{cloth, metal, plaster, thatch, tile};

/// Width and height of each surface's picture, in texels. The browser version's atlas is
/// 512 wide for six strips, 85 texels a strip; 256 a surface is three times as sharp, and
/// with the spans below puts a texel at 3 to 8 mm of surface, finer than a pixel of the
/// picture from more than a couple of meters off.
pub const GRAIN_TEXELS: u32 = 256;

/// How far below a surface's lightest grain its darkest would lie if the gray ran from
/// white to black, in meters. The patterns' joints and furrows are 0.4 to 0.5 of the gray
/// below their faces, so this makes a mortar joint or a bark furrow a centimeter deep,
/// which is what they are. (The browser version's `bumpScale` of 2.5 is in units of its
/// own texture coordinates and has no length to carry over.)
pub const GRAIN_RELIEF_METERS: f64 = 0.025;

/// What a texel's slope, in grays from one texel to the next, is multiplied by before it
/// is stored as a byte about its middle: the steepest slope there is, a mortar joint's
/// 0.4 from one texel to the next, halved by the two-texel difference it is measured
/// over, is 0.2, and twice that still fits the half a byte either side has.
pub const GRAIN_SLOPE_GAIN: f64 = 2.0;

/// Bytes in one texel of a surface's picture: the gray, its slope across, its slope up,
/// and one unused.
pub const GRAIN_CHANNELS: usize = 4;

/// The largest whole gray a texel holds.
const WHITE: f64 = 255.0;

/// Whether a surface has any grain: glass, what glows, water and plain paint are smooth,
/// as `plain` is in model-atlas.js, and are not looked up at all.
#[must_use]
pub fn has_grain(surface: Surface) -> bool {
  !matches!(
    surface,
    Surface::Plain | Surface::Glass | Surface::LitGlass | Surface::Glow | Surface::Water
  )
}

/// How much of a surface one repeat of its picture covers, in meters across and up. Each
/// follows from the size of the thing the pattern draws:
///
/// - bark: five furrows to a repeat, a furrow every 6 cm on an old trunk: 0.3 m round,
///   and as far along;
/// - leaf: mottling of a couple of centimeters on a spray 30 cm wide;
/// - stone: its coarse speckle 12 to a repeat, lichen and weathering patches of 10 cm;
/// - masonry: eight courses of 25 cm up and four blocks of 50 cm along: 2 m each way;
/// - brick: the masonry's pattern at brick size: four stretchers of 23 cm and their 1 cm
///   joints along (0.96 m) and eight courses of 7.5 cm up (0.6 m);
/// - plaster: five blotches to a repeat, each most of a meter: 3 m;
/// - wood and planking: four planks to a repeat, each 20 cm wide: 0.8 m across, and its
///   grain twice as far along (a piece of wood keeps a plank's lanes for its knots);
/// - thatch: sixty stalks' worth to a repeat at a couple of centimeters a bundle: 1.2 m;
/// - tile: six courses of 20 cm up the roof and five tiles of 24 cm across: 1.2 m;
/// - metal: ten hammer marks of 3 cm: 0.3 m;
/// - cloth: thirty-two threads at 4 mm, a coarse homespun: 0.125 m;
/// - earth: the ground's own grain, which the browser lays at 6 m a repeat for its fine
///   copy; clods of 10 cm want 1.5 m.
///
/// A surface with no grain answers one meter, which nothing reads.
#[must_use]
pub fn grain_span(surface: Surface) -> [f64; 2] {
  match surface {
    Surface::Bark | Surface::Metal | Surface::Leaf => [0.3, 0.3],
    Surface::Stone | Surface::FlagFloor | Surface::Earth => [1.5, 1.5],
    Surface::Masonry => [2.0, 2.0],
    Surface::Brick => [0.96, 0.6],
    Surface::Plaster => [3.0, 3.0],
    Surface::Wood | Surface::BoardFloor | Surface::Planking => [0.8, 1.6],
    Surface::Thatch | Surface::Tile => [1.2, 1.2],
    Surface::Cloth => [0.125, 0.125],
    Surface::Plain | Surface::Glass | Surface::LitGlass | Surface::Glow | Surface::Water => {
      [1.0, 1.0]
    }
  }
}

/// One texel of a surface's picture: the gray, 0–255, that the model's colour is
/// multiplied by at `across` and `up` its repeat, each 0–1. `up` is up a wall or a trunk,
/// or along a plank; the pictures are painted so that row 0 is `up` = 0.
#[must_use]
pub fn grain_pixel(surface: Surface, across: f64, up: f64) -> u8 {
  let gray = match surface {
    Surface::Bark => bark(across, up),
    Surface::Leaf => leaf(across, up),
    Surface::Stone | Surface::FlagFloor => stone(across, up),
    // The atlas's masonry runs its courses along its first coordinate.
    Surface::Masonry | Surface::Brick => masonry(up, across),
    Surface::Plaster => plaster(across, up),
    Surface::Wood => wood(across, up),
    Surface::BoardFloor | Surface::Planking => planks(across, up),
    Surface::Thatch => thatch(across, up),
    Surface::Tile => tile(across, up),
    Surface::Metal => metal(across, up),
    Surface::Cloth => cloth(across, up),
    Surface::Earth => return ground_detail_pixel(across, up),
    Surface::Plain | Surface::Glass | Surface::LitGlass | Surface::Glow | Surface::Water => 1.0,
  };
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to a whole number from 0 to 255"
  )]
  let byte = (gray.clamp(0.0, 1.0) * WHITE).round() as u8;

  byte
}

/// The gray at `across` and `up` as a number, 0–1, for measuring its slope.
fn gray_at(surface: Surface, across: f64, up: f64) -> f64 {
  f64::from(grain_pixel(
    surface,
    across.rem_euclid(1.0),
    up.rem_euclid(1.0),
  )) / WHITE
}

/// The byte a slope of nothing is stored as: the middle of a byte's range, as a whole
/// number so that flat grain reads back as exactly flat.
const FLAT_SLOPE: f64 = 128.0;

/// What a stored slope of nothing reads back as on the GPU, 0–1: what the shader takes
/// from every slope it reads.
pub const GRAIN_FLAT_SLOPE: f64 = FLAT_SLOPE / WHITE;

/// A slope as the byte it is stored as: [`GRAIN_SLOPE_GAIN`] times it of the byte's
/// range, about [`FLAT_SLOPE`].
fn slope_byte(slope: f64) -> u8 {
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to a whole number from 0 to 255"
  )]
  let byte = (FLAT_SLOPE + slope * GRAIN_SLOPE_GAIN * WHITE)
    .round()
    .clamp(0.0, WHITE) as u8;

  byte
}

/// The whole picture of one surface, [`GRAIN_TEXELS`] wide and high, row 0 first: for
/// each texel its gray, then how fast the gray changes across and up there, in grays a
/// texel (half the difference of the texels either side, wrapping at the edges, since the
/// picture repeats), stored by [`GRAIN_SLOPE_GAIN`], then an unused byte.
#[must_use]
pub fn grain_picture(surface: Surface) -> Vec<u8> {
  let side = f64::from(GRAIN_TEXELS);
  let step = 1.0 / side;

  rules::textures::painted(GRAIN_TEXELS, |across, up| {
    let slope = |ahead: f64, behind: f64| (ahead - behind) / 2.0;

    [
      grain_pixel(surface, across, up),
      slope_byte(slope(
        gray_at(surface, across + step, up),
        gray_at(surface, across - step, up),
      )),
      slope_byte(slope(
        gray_at(surface, across, up + step),
        gray_at(surface, across, up - step),
      )),
      0,
    ]
  })
}
