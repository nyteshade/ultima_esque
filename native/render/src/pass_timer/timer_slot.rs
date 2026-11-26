//! The buffers and progress of one frame being timed.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Receiver;

use super::frame_timing::QUERIES_PER_PASS;
use super::read_frame_times::RESULT_BYTES;
use super::timed_pass::TimedPass;
use crate::gpu::Gpu;

/// Queries one frame takes: two for each part.
#[expect(
  clippy::cast_possible_truncation,
  reason = "eleven parts: the count fits any integer type"
)]
pub(super) const QUERIES_PER_FRAME: u32 = TimedPass::COUNT as u32 * QUERIES_PER_PASS;

/// Where one timed frame is on its way from the GPU to a figure.
pub(super) enum SlotStage {
  /// No frame has been submitted with this slot: it is free, or was just taken by a frame
  /// that is still being recorded. The timer's `SlotLedger` knows which.
  Idle,
  /// The frame was submitted. The flag turns true once the GPU has finished it.
  Drawing(Arc<AtomicBool>),
  /// The timestamps were resolved and the readable copy is being mapped; the map's outcome
  /// arrives here.
  Reading(Receiver<Result<(), wgpu::BufferAsyncError>>),
}

/// The two buffers one timed frame needs, and how far it has got. Its timestamps go to its
/// own stretch of the timer's query set: `QUERIES_PER_FRAME` queries from
/// [`TimerSlot::first_query`].
pub(super) struct TimerSlot {
  /// Query results resolve only into a `QUERY_RESOLVE` buffer, which cannot also be `MAP_READ`.
  pub(super) resolved: wgpu::Buffer,
  /// The copy of `resolved` that the CPU can map.
  pub(super) readable: wgpu::Buffer,
  /// How far this slot's frame has got.
  pub(super) stage: SlotStage,
  /// One bit per part of the frame that asked for a timestamp, by `TimedPass::index`. Set
  /// while the frame is recorded, through a shared borrow of the timer.
  pub(super) ran: Cell<u32>,
}

impl TimerSlot {
  /// The first of the queries that belong to slot `number`, in the timer's query set.
  pub(super) fn first_query(number: u32) -> u32 {
    number * QUERIES_PER_FRAME
  }

  /// A slot no frame has used yet, with its two buffers made on `gpu`.
  pub(super) fn new(gpu: &Gpu) -> Self {
    let buffer = |label, usage| {
      gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: RESULT_BYTES as wgpu::BufferAddress,
        usage,
        mapped_at_creation: false,
      })
    };

    Self {
      resolved: buffer(
        "pass timer resolve",
        wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
      ),
      readable: buffer(
        "pass timer readback",
        wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
      ),
      stage: SlotStage::Idle,
      ran: Cell::new(0),
    }
  }
}
