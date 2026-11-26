//! Adapter, device and queue.

use crate::probe_error::ProbeError;
use crate::uncaptured_errors::UncapturedErrors;

/// The GPU objects every renderer needs, plus what the adapter told us.
pub struct Gpu {
  /// The physical GPU that was chosen.
  pub(crate) adapter: wgpu::Adapter,
  /// Creates every GPU resource.
  pub device: wgpu::Device,
  /// Submits work to the GPU.
  pub queue: wgpu::Queue,
  /// `Features::TIMESTAMP_QUERY` was available and has been enabled on the device.
  pub timestamp_queries: bool,
  /// What wgpu reported that no call returned.
  uncaptured_errors: UncapturedErrors,
}

impl Gpu {
  /// Pick an adapter and open a device on it.
  ///
  /// `compatible_surface` is `None` for offscreen work. With a window, pass its surface so the
  /// adapter chosen is one that can present to it.
  ///
  /// # Errors
  /// [`ProbeError::NoAdapter`] or [`ProbeError::NoDevice`].
  pub async fn request(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'_>>,
  ) -> Result<Self, ProbeError> {
    let adapter = instance
      .request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface,
        ..Default::default()
      })
      .await
      .map_err(ProbeError::NoAdapter)?;

    // A device has exactly the features it was asked for, so an optional feature is requested
    // only when the adapter offers it.
    let required_features = adapter.features() & wgpu::Features::TIMESTAMP_QUERY;

    let (device, queue) = adapter
      .request_device(&wgpu::DeviceDescriptor {
        label: Some("probe device"),
        required_features,
        ..Default::default()
      })
      .await
      .map_err(ProbeError::NoDevice)?;
    let uncaptured_errors = UncapturedErrors::install(&device);

    Ok(Self {
      timestamp_queries: required_features.contains(wgpu::Features::TIMESTAMP_QUERY),
      adapter,
      device,
      queue,
      uncaptured_errors,
    })
  }

  /// Fail if wgpu reported an error since the last check. Call after submitting work.
  ///
  /// # Errors
  /// [`ProbeError::Gpu`] carrying wgpu's message.
  pub fn check_errors(&self) -> Result<(), ProbeError> {
    self.uncaptured_errors.check()
  }

  /// Print the adapter, the backend and which kinds of timestamp query it supports.
  pub fn print_info(&self) {
    let info = self.adapter.get_info();
    let features = self.adapter.features();
    println!("adapter:      {}", info.name);
    println!("backend:      {:?}", info.backend);
    println!("device type:  {:?}", info.device_type);
    println!("driver:       {} {}", info.driver, info.driver_info);
    println!(
      "timestamp queries: pass boundaries={} inside encoders={} inside passes={}",
      features.contains(wgpu::Features::TIMESTAMP_QUERY),
      features.contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS),
      features.contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_PASSES),
    );
  }
}
