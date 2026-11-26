//! Where the passes of one frame write their timestamps.

use std::cell::Cell;

use super::timed_pass::TimedPass;

/// Timestamps taken per part: one as it begins, one as it ends.
pub(super) const QUERIES_PER_PASS: u32 = 2;

/// Which of a part's render passes one is. A part that is a single pass is `Whole`; a part
/// made of several marks its first and its last, and those between take no timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpanPart {
  /// The part's only pass: both timestamps.
  Whole,
  /// The first of several: the beginning.
  First,
  /// Neither first nor last: no timestamp.
  Middle,
  /// The last of several: the end.
  Last,
}

/// One frame's share of a `PassTimer`: handed to whatever records the frame's passes, which
/// asks it where each part's timestamps go.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FrameTiming<'timer> {
  /// Where the GPU writes the timestamps.
  pub(super) queries: &'timer wgpu::QuerySet,
  /// The first query of this frame's slot: two queries per part follow, in the order of
  /// `TimedPass::ALL`.
  pub(super) first_query: u32,
  /// One bit per part, by `TimedPass::index`: set once the part has asked for a timestamp,
  /// so a part the frame never ran is told from one the GPU failed to record.
  pub(super) ran: &'timer Cell<u32>,
}

impl FrameTiming<'_> {
  /// The value for `RenderPassDescriptor::timestamp_writes` of one render pass of `pass`,
  /// or `None` for a pass that takes no timestamp.
  pub(crate) fn writes(
    &self,
    pass: TimedPass,
    part: SpanPart,
  ) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
    // Eleven parts: the index fits any integer type.
    let index = u32::try_from(pass.index()).unwrap_or(0);
    let begin = self.first_query + index * QUERIES_PER_PASS;

    self.ran.set(self.ran.get() | (1 << index));

    // A pass may name one index or both, but wgpu refuses a pass that names neither.
    let (beginning, end) = match part {
      SpanPart::Whole => (Some(begin), Some(begin + 1)),
      SpanPart::First => (Some(begin), None),
      SpanPart::Middle => return None,
      SpanPart::Last => (None, Some(begin + 1)),
    };

    Some(wgpu::RenderPassTimestampWrites {
      query_set: self.queries,
      beginning_of_pass_write_index: beginning,
      end_of_pass_write_index: end,
    })
  }
}

/// The value for `timestamp_writes` when a frame may or may not be timed.
pub(crate) fn writes_of<'timing>(
  timing: Option<&'timing FrameTiming<'_>>,
  pass: TimedPass,
  part: SpanPart,
) -> Option<wgpu::RenderPassTimestampWrites<'timing>> {
  timing.and_then(|timing| timing.writes(pass, part))
}
