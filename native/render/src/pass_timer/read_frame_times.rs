//! A frame's timestamps, read from the GPU and turned into times.

use super::frame_times::FrameTimes;
use super::frame_timing::QUERIES_PER_PASS;
use super::pass_time::PassTime;
use super::timed_pass::TimedPass;
use crate::gpu::Gpu;
use crate::render_error::RenderError;

/// Bytes one timestamp occupies: one unsigned 64-bit tick count.
const TIMESTAMP_BYTES: usize = size_of::<u64>();

/// Bytes the resolved timestamps of one frame occupy.
pub(super) const RESULT_BYTES: usize =
  TimedPass::COUNT * QUERIES_PER_PASS as usize * TIMESTAMP_BYTES;

/// What a timestamp the GPU never wrote resolves to. wgpu 30 zero-fills unwritten query slots.
const UNWRITTEN_TIMESTAMP: u64 = 0;

/// The time between one part's two timestamps, in backend ticks.
fn pass_time(begin: u64, end: u64, nanoseconds_per_tick: f64) -> PassTime {
  if begin == UNWRITTEN_TIMESTAMP || end == UNWRITTEN_TIMESTAMP || end < begin {
    return PassTime::NotRecorded;
  }

  let elapsed_ticks = end - begin;
  #[expect(
    clippy::cast_precision_loss,
    reason = "exact below 2^53 ticks, which is over 100 days at one tick per nanosecond"
  )]
  let elapsed_ticks = elapsed_ticks as f64;

  PassTime::Nanoseconds(elapsed_ticks * nanoseconds_per_tick)
}

/// One timestamp as a time on the GPU's own clock, in nanoseconds.
fn clock_nanoseconds(ticks: u64, nanoseconds_per_tick: f64) -> f64 {
  #[expect(
    clippy::cast_precision_loss,
    reason = "exact below 2^53 ticks, which is over 100 days at one tick per nanosecond; \
              beyond that it is off by a tick or two, far below what a frame is measured to"
  )]
  let ticks = ticks as f64;

  ticks * nanoseconds_per_tick
}

/// Reads every part's two timestamps out of a mapped result buffer, unmaps it and works out
/// the time between each pair. `ran` has one bit per part that the frame ran, by
/// `TimedPass::index`; the others come back as [`PassTime::NotRun`].
pub(super) fn read_frame_times(
  gpu: &Gpu,
  readable: &wgpu::Buffer,
  ran: u32,
) -> Result<FrameTimes, RenderError> {
  let bytes = readable
    .get_mapped_range(..)
    .map_err(RenderError::MappedRange)?
    .to_vec();
  // The borrowed view above is already dropped; `unmap` panics while one is alive.
  readable.unmap();

  if bytes.len() != RESULT_BYTES {
    return Err(RenderError::TimestampBytes {
      found: bytes.len(),
      expected: RESULT_BYTES,
    });
  }

  // Timestamps are in backend ticks; the queue knows how many nanoseconds one tick is.
  let nanoseconds_per_tick = f64::from(gpu.queue.get_timestamp_period());
  // The length was checked above, so nothing is left over.
  let (stamps, _) = bytes.as_chunks::<TIMESTAMP_BYTES>();
  let mut ticks = stamps.iter().map(|stamp| u64::from_ne_bytes(*stamp));
  let mut times = [PassTime::NotRun; TimedPass::COUNT];
  // The earliest beginning and the latest end among the parts that were recorded.
  let mut whole: Option<(u64, u64)> = None;

  for (index, time) in (0..).zip(&mut times) {
    let begin = ticks.next().unwrap_or(UNWRITTEN_TIMESTAMP);
    let end = ticks.next().unwrap_or(UNWRITTEN_TIMESTAMP);

    if ran & (1 << index) != 0 {
      *time = pass_time(begin, end, nanoseconds_per_tick);

      if matches!(time, PassTime::Nanoseconds(_)) {
        whole = Some(whole.map_or((begin, end), |(first, last)| {
          (first.min(begin), last.max(end))
        }));
      }
    }
  }

  // A frame with a part the GPU failed to record has no whole time: its first beginning or
  // its last end may be the one that is missing.
  Ok(match whole {
    Some((first, last)) if !times.contains(&PassTime::NotRecorded) => {
      FrameTimes::new(times, pass_time(first, last, nanoseconds_per_tick)).spanning(
        clock_nanoseconds(first, nanoseconds_per_tick),
        clock_nanoseconds(last, nanoseconds_per_tick),
      )
    }
    Some(_) => FrameTimes::new(times, PassTime::NotRecorded),
    None => FrameTimes::new(times, PassTime::NotRun),
  })
}
