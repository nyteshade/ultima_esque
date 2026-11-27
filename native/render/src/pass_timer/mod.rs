//! How long the GPU spent on each part of a frame.
//!
//! - `timed_pass.rs`: [`TimedPass`], the parts that are timed.
//! - `pass_timer.rs`: [`PassTimer`], timestamp queries for every part, read back later.
//! - `frame_timing.rs`: `FrameTiming`, where one frame's passes write their timestamps.
//! - `frame_times.rs`: [`FrameTimes`], one frame's answer.
//! - `pass_time.rs`: [`PassTime`], one part's answer.
//! - `read_frame_times.rs`: `read_frame_times`, a frame's timestamps turned into times.
//! - `timer_slot.rs`: `TimerSlot`, the buffers and progress of one frame being timed.
//! - `slot_ledger.rs`: `SlotLedger`, which slot each frame holds and how many were held at
//!   once.

mod frame_times;
mod frame_timing;
mod pass_time;
mod pass_timer;
mod read_frame_times;
mod slot_ledger;
mod timed_pass;
mod timer_slot;

pub use frame_times::FrameTimes;
pub(crate) use frame_timing::{FrameTiming, SpanPart, compute_writes_of, writes_of};
pub use pass_time::PassTime;
pub use pass_timer::PassTimer;
pub use timed_pass::TimedPass;
