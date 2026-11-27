//! Filling one buffer of the device's own samples from the mixer.

use cpal::{FromSample, Sample};

use crate::mixer::Mixer;

/// How many frames the mixer fills at a time into the callback's own buffer, which is
/// made once before the stream starts: about 11 ms at 48 kHz, more than one buffer of most
/// devices, so most buffers are filled in one go.
pub const SCRATCH_FRAMES: usize = 512;

/// Fills `data`, frames of `channels` samples each of type `T`, from `mixer`, working
/// through `scratch` a part at a time. Left and right go to the first two channels; a
/// device of one channel hears both halved, as Web Audio mixes stereo down to mono; any
/// further channels are silent. Allocates nothing.
pub fn write_frames<T>(
  data: &mut [T],
  channels: usize,
  mixer: &mut Mixer,
  scratch: &mut [[f32; 2]; SCRATCH_FRAMES],
) where
  T: Sample + FromSample<f32>,
{
  if channels == 0 {
    return;
  }

  for block in data.chunks_mut(channels * SCRATCH_FRAMES) {
    let frames = block.len() / channels;
    let Some(part) = scratch.get_mut(..frames) else {
      continue;
    };

    mixer.render(part);

    for (out, [left, right]) in block.chunks_mut(channels).zip(part.iter()) {
      match out {
        [only] => *only = T::from_sample(f32::midpoint(*left, *right)),
        [first, second, rest @ ..] => {
          *first = T::from_sample(*left);
          *second = T::from_sample(*right);

          for silent in rest {
            *silent = T::EQUILIBRIUM;
          }
        }
        [] => {}
      }
    }
  }
}
