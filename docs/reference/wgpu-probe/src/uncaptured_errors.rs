//! Collects the errors wgpu would otherwise panic on.

use std::sync::{Arc, Mutex, PoisonError};

use crate::probe_error::ProbeError;

/// The errors a device reported outside any error scope.
///
/// wgpu does not return validation errors from the call that caused them. It hands them to the
/// device's uncaptured-error handler, and the default handler panics. Installing this replaces
/// the panic with a list that [`UncapturedErrors::check`] turns into a [`ProbeError`].
pub(crate) struct UncapturedErrors {
  /// Messages in the order wgpu reported them. The handler may run on another thread.
  messages: Arc<Mutex<Vec<String>>>,
}

impl UncapturedErrors {
  /// Replace `device`'s panicking handler with one that records each error.
  pub(crate) fn install(device: &wgpu::Device) -> Self {
    let messages = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&messages);
    device.on_uncaptured_error(Arc::new(move |error: wgpu::Error| {
      // A poisoned lock only means another thread panicked mid-push; the list is still usable.
      recorded
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(error.to_string());
    }));

    Self { messages }
  }

  /// Fail with the oldest error reported since the last call, if there was one.
  ///
  /// # Errors
  /// [`ProbeError::Gpu`] carrying wgpu's message.
  pub(crate) fn check(&self) -> Result<(), ProbeError> {
    let mut messages = self.messages.lock().unwrap_or_else(PoisonError::into_inner);
    let oldest = messages.drain(..).next();

    match oldest {
      Some(message) => Err(ProbeError::Gpu(message)),
      None => Ok(()),
    }
  }
}
