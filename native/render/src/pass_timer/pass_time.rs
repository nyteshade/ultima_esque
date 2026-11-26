//! One part's GPU time.

/// What the GPU's timestamps said about one part of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PassTime {
  /// The part took this long on the GPU, in nanoseconds.
  Nanoseconds(f64),
  /// A timestamp came back as 0 or the end came before the beginning: the GPU did not record
  /// this part. Left out of any figures and counted beside them.
  NotRecorded,
  /// The frame did not run this part: no avatar was shown, say. Nothing was lost.
  NotRun,
}
