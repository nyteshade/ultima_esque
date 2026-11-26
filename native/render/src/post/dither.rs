//! The grain that hides the steps between the colours a picture can store.

use crate::shader_source::WgslConstant;
use crate::srgb::srgb_constants;

/// The WGSL of the grain, for [`crate::shader_source::shader_module`] to put ahead of the
/// output's shader, after srgb.wgsl. It needs [`dither_constants`] written ahead of it.
pub(super) const DITHER_WGSL: &str = include_str!("dither.wgsl");

/// The two figures a pixel's place is weighed by, across and down, in the pattern of grain
/// called interleaved gradient noise. Same values as in Jorge Jimenez, "Next Generation
/// Post Processing in Call of Duty: Advanced Warfare" (SIGGRAPH 2014), where they were
/// chosen so that the grain of any three by three pixels is spread evenly from 0 to 1.
const NOISE_WEAVE: [f32; 2] = [0.067_110_56, 0.005_837_15];

/// What the weighed place's fraction is multiplied by before its own fraction is the
/// grain. Same value as in Jimenez's interleaved gradient noise.
const NOISE_SPREAD: f32 = 52.982_918;

/// How many bits a target of `format` keeps of each of red, green and blue, for the
/// formats whose colours are whole steps from black to white. `None` for the others: a
/// format of floats has no steps worth hiding, and one this build does not know is left
/// alone.
fn channel_bits(format: wgpu::TextureFormat) -> Option<u32> {
  use wgpu::TextureFormat as Format;

  match format {
    Format::Rgba8Unorm | Format::Rgba8UnormSrgb | Format::Bgra8Unorm | Format::Bgra8UnormSrgb => {
      Some(u8::BITS)
    }
    Format::Rgb10a2Unorm => Some(RGB10_BITS),
    Format::Rgba16Unorm => Some(u16::BITS),
    _ => None,
  }
}

/// Bits of each colour in the format that packs three colours of ten bits and two of
/// alpha into 32.
const RGB10_BITS: u32 = 10;

/// The grain a target of `format` needs, as WGSL `const` lines for dither.wgsl, with the
/// sRGB curve's figures that it encodes and decodes by.
///
/// The grain is one step of the format wide, from half a step under to half a step over:
/// the least that makes the mean of what is stored over a few pixels equal what was to be
/// stored, however it falls between two steps. The step is one part in the largest number
/// the format's bits hold. It is added in the encoding the target stores, since that is
/// where the steps are even: a format that encodes to sRGB as it stores (`is_srgb`) has
/// its steps in sRGB, so the colour is encoded, given its grain and decoded again for the
/// target to encode. A format with no steps gets a step of zero, and so no grain.
pub(super) fn dither_constants(format: wgpu::TextureFormat) -> Vec<WgslConstant> {
  let step = channel_bits(format).map_or(0.0, |bits| {
    // The largest number `bits` bits hold: 255 for eight.
    let largest = (1_u32 << bits) - 1;
    #[expect(
      clippy::cast_precision_loss,
      reason = "at most 65535, which a single-precision float holds exactly"
    )]
    let largest = largest as f32;

    1.0 / largest
  });
  let mut constants = srgb_constants();

  constants.extend([
    WgslConstant::F32("DITHER_STEP", step),
    WgslConstant::Bool("DITHER_IN_SRGB", format.is_srgb()),
  ]);
  constants.extend(noise_constants());

  constants
}

/// The two figures of the grain's pattern alone, as WGSL `const` lines, for a shader that
/// thins a thing out pixel by pixel with the same pattern (things/things.wgsl).
pub(crate) fn noise_constants() -> [WgslConstant; 2] {
  [
    WgslConstant::Vec2("DITHER_WEAVE", NOISE_WEAVE),
    WgslConstant::F32("DITHER_SPREAD", NOISE_SPREAD),
  ]
}
