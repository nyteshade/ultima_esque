//! Keeping the builder threads behind the frame's own.

/// Asks the system to run the calling thread behind the program's own whenever both want a
/// processor: a chunk, a model or a patch of grass built a few milliseconds later costs
/// nothing, and a frame kept waiting for a processor is seen. The chunk and grass builders
/// call it as they start. Returns whether the system took the request: on macOS the thread
/// is given the "utility" quality of service, for work the user does not wait on; on a
/// system without one, nothing is asked and the threads run as they were.
pub(crate) fn yield_to_the_frame() -> bool {
  lowered()
}

/// The request itself, on macOS.
#[cfg(target_os = "macos")]
fn lowered() -> bool {
  #[expect(
    unsafe_code,
    reason = "a call into the system's thread library, which Rust has no safe form of"
  )]
  // SAFETY: `pthread_set_qos_class_self_np` changes only the calling thread's own quality of
  // service; it takes plain values, reads and keeps no pointer, and reports failure by its
  // result, which is checked.
  let result =
    unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_UTILITY, 0) };

  result == 0
}

/// On a system with no such request, nothing is asked.
#[cfg(not(target_os = "macos"))]
fn lowered() -> bool {
  false
}
