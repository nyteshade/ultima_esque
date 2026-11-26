//! GPU time of every part of a frame, measured with timestamp queries and read back without
//! blocking.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, TryRecvError};

use super::frame_times::FrameTimes;
use super::frame_timing::FrameTiming;
use super::read_frame_times::{RESULT_BYTES, read_frame_times};
use super::slot_ledger::SlotLedger;
use super::timer_slot::{QUERIES_PER_FRAME, SlotStage, TimerSlot};
use crate::gpu::Gpu;
use crate::render_error::RenderError;

/// The most frames that can be on their way through a timer at once: as many as one query
/// set has queries for. wgpu allows a query set [`wgpu::QUERY_SET_MAX_QUERIES`] queries
/// (4096) and a frame takes `QUERIES_PER_FRAME` (16), which makes 256.
///
/// One set, because Metal will not make many: with a set per frame, the 34th could not be
/// made ("Cannot allocate sample buffer") and wgpu 30.0.2 then lost the device. A window
/// needs far fewer than 256 (see [`PassTimer`]); a frame that finds them all held is drawn
/// untimed and counted.
const MOST_SLOTS: u32 = wgpu::QUERY_SET_MAX_QUERIES / QUERIES_PER_FRAME;

/// Measures how long the GPU spends on each part of each frame.
///
/// A frame's timestamps are resolved only after the GPU has finished that frame. On Apple
/// silicon the end timestamp is written late: resolved in the pass's own command buffer it
/// read back as 0 for 29% to 53% of passes (M3 Max, Metal, wgpu 30.0.2; see
/// `docs/reference/wgpu-probe/src/pass_timer.rs`).
///
/// So a frame holds a slot (a stretch of the query set and two buffers) from before it is
/// recorded until its times are read, and how many frames do so at once is not the timer's
/// to decide. A run that waits for each frame holds one. A window holds one for every frame
/// the GPU has not finished, which the display's queue of pictures limits, not this crate;
/// then one for every frame whose resolve is waiting its turn on the GPU behind the frames
/// submitted after it; then those whose results are being mapped. A fixed count of four
/// left 628 of 1499 frames of a window bench untimed. The timer therefore makes a slot
/// whenever every one is held, up to `MOST_SLOTS`, and reports the most it held at once
/// ([`PassTimer::most_frames_at_once`]) so that a run can say what it needed.
pub struct PassTimer {
  /// Where the GPU writes the timestamps: `QUERIES_PER_FRAME` for each of `MOST_SLOTS`.
  queries: wgpu::QuerySet,
  /// One per frame that has been on its way at once. Never shrinks.
  slots: Vec<TimerSlot>,
  /// Which slots are held, and how many frames' times have and have not arrived.
  ledger: SlotLedger,
}

impl PassTimer {
  /// A timer for `gpu`, or `None` when the GPU cannot take timestamps at pass boundaries.
  #[must_use]
  pub fn new(gpu: &Gpu) -> Option<Self> {
    gpu.timestamp_queries.then(|| Self {
      queries: gpu.device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("pass timer queries"),
        ty: wgpu::QueryType::Timestamp,
        count: MOST_SLOTS * QUERIES_PER_FRAME,
      }),
      slots: Vec::new(),
      // A `u32` fits `usize` on every platform wgpu runs on; were it not to, one slot still
      // times a run that waits for each frame.
      ledger: SlotLedger::new(usize::try_from(MOST_SLOTS).unwrap_or(1)),
    })
  }

  /// Frames that were drawn with this timer and whose times have not been returned. While
  /// frames are on their way this counts them; after [`PassTimer::collect_blocking`] every
  /// frame has either arrived or not, so what is left is frames that went untimed: their
  /// times could not be read, or they found every slot there may be held.
  #[must_use]
  pub fn untimed_frames(&self) -> u64 {
    self.ledger.without_times()
  }

  /// The most frames that were on their way through the timer at once: recorded, being
  /// drawn, or having their times read. This is also how many slots the timer made.
  #[must_use]
  pub fn most_frames_at_once(&self) -> usize {
    self.ledger.most_held()
  }

  /// Takes a slot for the frame about to be recorded: a free one, or a new one with its
  /// buffers made on `gpu` when every slot is held by a frame still on its way. `None`, and
  /// one more untimed frame, when as many slots as there may be are all held.
  pub(crate) fn reserve(&mut self, gpu: &Gpu) -> Option<usize> {
    let number = self.ledger.take()?;

    match self.slots.get_mut(number) {
      Some(slot) => {
        slot.stage = SlotStage::Idle;
        slot.ran.set(0);
      }
      // The ledger hands out a number one past the last only when every slot is held.
      None => self.slots.push(TimerSlot::new(gpu)),
    }

    Some(number)
  }

  /// Where the passes of the frame that holds `slot` write their timestamps, or `None` for
  /// a slot this timer does not have.
  pub(crate) fn timing(&self, slot: usize) -> Option<FrameTiming<'_>> {
    let held = self.slots.get(slot)?;

    Some(FrameTiming {
      queries: &self.queries,
      first_query: TimerSlot::first_query(u32::try_from(slot).ok()?),
      ran: &held.ran,
    })
  }

  /// Notes that the frame holding `slot` has just been submitted, and asks to be told when the
  /// GPU has finished it.
  pub(crate) fn submitted(&mut self, gpu: &Gpu, slot: usize) {
    let Some(slot) = self.slots.get_mut(slot) else {
      return;
    };
    let finished = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&finished);

    gpu
      .queue
      .on_submitted_work_done(move || flag.store(true, Ordering::Release));
    slot.stage = SlotStage::Drawing(finished);
  }

  /// Moves every timed frame one step on without waiting, and returns the times that
  /// arrived. A window's frame loop calls this once a frame, after [`Gpu::poll`]; a frame's
  /// times arrive a few frames after the frame.
  ///
  /// # Errors
  /// [`RenderError::BufferMap`], [`RenderError::BufferMapNotReported`],
  /// [`RenderError::MappedRange`] or [`RenderError::TimestampBytes`] if a result cannot be
  /// read.
  pub fn collect(&mut self, gpu: &Gpu) -> Result<Vec<FrameTimes>, RenderError> {
    let mut times = Vec::new();
    let mut resolve: Option<wgpu::CommandEncoder> = None;
    let mut to_map = Vec::new();

    for ((number, first_query), slot) in (0..)
      .zip((0..).map(TimerSlot::first_query))
      .zip(&mut self.slots)
    {
      match &slot.stage {
        SlotStage::Idle => {}
        SlotStage::Drawing(finished) => {
          if finished.load(Ordering::Acquire) {
            let encoder = resolve.get_or_insert_with(|| {
              gpu
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                  label: Some("pass timer resolve"),
                })
            });

            encoder.resolve_query_set(
              &self.queries,
              first_query..first_query + QUERIES_PER_FRAME,
              &slot.resolved,
              0,
            );
            encoder.copy_buffer_to_buffer(
              &slot.resolved,
              0,
              &slot.readable,
              0,
              RESULT_BYTES as wgpu::BufferAddress,
            );
            to_map.push(slot);
          }
        }
        SlotStage::Reading(outcome) => match outcome.try_recv() {
          Ok(mapped) => {
            slot.stage = SlotStage::Idle;

            let read = mapped
              .map_err(RenderError::BufferMap)
              .and_then(|()| read_frame_times(gpu, &slot.readable, slot.ran.get()));

            match read {
              Ok(frame) => {
                self.ledger.arrived(number);
                times.push(frame);
              }
              Err(error) => {
                self.ledger.lost(number);

                return Err(error);
              }
            }
          }
          Err(TryRecvError::Empty) => {}
          Err(TryRecvError::Disconnected) => {
            slot.stage = SlotStage::Idle;
            self.ledger.lost(number);

            return Err(RenderError::BufferMapNotReported);
          }
        },
      }
    }

    if let Some(encoder) = resolve {
      gpu.queue.submit([encoder.finish()]);
    }

    // Mapped only now: the map waits for the copy above, which must be submitted first.
    for slot in to_map {
      let (sender, receiver) = mpsc::channel();

      slot
        .readable
        .map_async(wgpu::MapMode::Read, .., move |mapped| {
          // The receiver is gone only if the timer was dropped, so there is no one to tell.
          let _ = sender.send(mapped);
        });
      slot.stage = SlotStage::Reading(receiver);
    }

    Ok(times)
  }

  /// Waits for the GPU to finish every submitted frame and returns all their times. For
  /// unattended runs, where each frame is measured before the next begins.
  ///
  /// # Errors
  /// [`RenderError::GpuWait`] when the GPU does not finish in time, or any error of
  /// [`PassTimer::collect`].
  pub fn collect_blocking(&mut self, gpu: &Gpu) -> Result<Vec<FrameTimes>, RenderError> {
    // First wait: the frames finish, so their timestamps can be resolved. Second wait: the
    // resolved copies are mapped, so they can be read.
    gpu.wait()?;

    let mut times = self.collect(gpu)?;

    gpu.wait()?;
    times.extend(self.collect(gpu)?);

    Ok(times)
  }
}
