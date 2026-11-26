//! GPU time of one pass, measured with timestamp queries.

use crate::probe_error::ProbeError;
use crate::read_buffer::read_buffer;
use crate::wait_for_gpu::wait_for_gpu;

/// Timestamps taken per pass: one as it begins, one as it ends.
const QUERY_COUNT: u32 = 2;

/// Bytes the resolved timestamps occupy: each is one unsigned 64-bit tick count.
const RESULT_BYTES: usize = QUERY_COUNT as usize * size_of::<u64>();

/// What a timestamp the GPU never wrote resolves to. wgpu 30 zero-fills unwritten query slots.
const UNWRITTEN_TIMESTAMP: u64 = 0;

/// Measures how long the GPU spent on one render pass.
///
/// Needs `Features::TIMESTAMP_QUERY` on the device, which covers the begin and end of a pass.
/// Timestamps between arbitrary commands need `TIMESTAMP_QUERY_INSIDE_ENCODERS` or
/// `TIMESTAMP_QUERY_INSIDE_PASSES`, which Metal on Apple silicon does not offer.
pub struct PassTimer {
  /// Where the GPU writes the two timestamps.
  queries: wgpu::QuerySet,
  /// Query results resolve only into a `QUERY_RESOLVE` buffer, which cannot also be `MAP_READ`.
  resolved: wgpu::Buffer,
  /// The copy of `resolved` that the CPU can map.
  readable: wgpu::Buffer,
}

impl PassTimer {
  /// Create the query set and its two buffers. `device` must have `Features::TIMESTAMP_QUERY`.
  #[must_use]
  pub fn new(device: &wgpu::Device) -> Self {
    Self {
      queries: device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("pass timer queries"),
        ty: wgpu::QueryType::Timestamp,
        count: QUERY_COUNT,
      }),
      resolved: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("pass timer resolve"),
        size: RESULT_BYTES as wgpu::BufferAddress,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
      }),
      readable: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("pass timer readback"),
        size: RESULT_BYTES as wgpu::BufferAddress,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
      }),
    }
  }

  /// The value for `RenderPassDescriptor::timestamp_writes` of the pass to time.
  #[must_use]
  pub fn timestamp_writes(&self) -> wgpu::RenderPassTimestampWrites<'_> {
    wgpu::RenderPassTimestampWrites {
      query_set: &self.queries,
      beginning_of_pass_write_index: Some(0),
      end_of_pass_write_index: Some(1),
    }
  }

  /// Wait for the timed pass to finish, then return how long it took, in nanoseconds. Call
  /// after the encoder holding the pass has been submitted.
  ///
  /// The timestamps are resolved here, in a submission of their own made only once the pass
  /// has finished on the GPU, and that order is the point. On Apple silicon the end timestamp
  /// is written late: resolved in the pass's own command buffer, or in the next one without
  /// waiting, it read back as 0 for 29% to 53% of passes (Apple M3 Max, Metal, wgpu 30.0.2,
  /// 1200 passes per trial). Resolved after the pass had finished, 0 of 2400 were lost. A frame
  /// loop gets the same order without blocking by resolving frame N's timestamps from the
  /// `Queue::on_submitted_work_done` callback of frame N, or simply a few frames later.
  ///
  /// Returns `None` if a timestamp was still not recorded.
  ///
  /// # Errors
  /// Any error of waiting for the GPU or mapping the result buffer, or
  /// [`ProbeError::TimestampBytes`] if the result is not two timestamps.
  pub fn read_nanoseconds(
    &self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
  ) -> Result<Option<f64>, ProbeError> {
    wait_for_gpu(device)?;

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some("pass timer resolve"),
    });
    encoder.resolve_query_set(&self.queries, 0..QUERY_COUNT, &self.resolved, 0);
    encoder.copy_buffer_to_buffer(
      &self.resolved,
      0,
      &self.readable,
      0,
      RESULT_BYTES as wgpu::BufferAddress,
    );
    queue.submit([encoder.finish()]);

    let bytes = read_buffer(device, &self.readable)?;
    let Ok(raw) = <[u8; RESULT_BYTES]>::try_from(bytes.as_slice()) else {
      return Err(ProbeError::TimestampBytes {
        found: bytes.len(),
        expected: RESULT_BYTES,
      });
    };
    let [begin, end]: [u64; QUERY_COUNT as usize] = bytemuck::cast(raw);
    if begin == UNWRITTEN_TIMESTAMP || end == UNWRITTEN_TIMESTAMP || end < begin {
      return Ok(None);
    }

    // Timestamps are in backend ticks; the queue knows how many nanoseconds one tick is.
    let elapsed_ticks = end - begin;
    #[expect(
      clippy::cast_precision_loss,
      reason = "exact below 2^53 ticks, which is over 100 days at one tick per nanosecond"
    )]
    let elapsed_ticks = elapsed_ticks as f64;

    Ok(Some(
      elapsed_ticks * f64::from(queue.get_timestamp_period()),
    ))
  }
}
