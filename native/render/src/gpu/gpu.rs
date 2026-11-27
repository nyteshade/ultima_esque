//! Adapter, device and queue.

use super::uncaptured_errors::UncapturedErrors;
use super::wait_for_gpu::wait_for_gpu;
use crate::render_error::RenderError;

/// The GPU objects every renderer needs. The only way a `wgpu::Device` is made here, so every
/// device has the handler that turns wgpu's validation panics into errors.
pub struct Gpu {
  /// The physical GPU that was chosen.
  pub(crate) adapter: wgpu::Adapter,
  /// Creates every GPU resource.
  pub(crate) device: wgpu::Device,
  /// Submits work to the GPU.
  pub(crate) queue: wgpu::Queue,
  /// `Features::TIMESTAMP_QUERY` was available and has been enabled on the device.
  pub(crate) timestamp_queries: bool,
  /// What wgpu reported that no call returned.
  uncaptured_errors: UncapturedErrors,
}

impl Gpu {
  /// Open a device for drawing with no window: screenshots and unattended benches.
  ///
  /// # Errors
  /// [`RenderError::NoAdapter`] or [`RenderError::NoDevice`].
  pub fn offscreen() -> Result<Self, RenderError> {
    // No window system is involved, so the instance gets no display handle.
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());

    Self::request(&instance, None)
  }

  /// Pick an adapter and open a device on it. With a window, `compatible_surface` is its
  /// surface, so the adapter chosen is one that can present to it.
  pub(crate) fn request(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'_>>,
  ) -> Result<Self, RenderError> {
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
      power_preference: wgpu::PowerPreference::HighPerformance,
      compatible_surface,
      ..Default::default()
    }))
    .map_err(RenderError::NoAdapter)?;

    // A device has exactly the features it was asked for, so an optional feature is requested
    // only when the adapter offers it.
    let required_features = adapter.features() & wgpu::Features::TIMESTAMP_QUERY;

    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
      label: Some("overland device"),
      required_features,
      ..Default::default()
    }))
    .map_err(RenderError::NoDevice)?;
    let uncaptured_errors = UncapturedErrors::install(&device);

    Ok(Self {
      timestamp_queries: required_features.contains(wgpu::Features::TIMESTAMP_QUERY),
      adapter,
      device,
      queue,
      uncaptured_errors,
    })
  }

  /// Fail if wgpu reported an error since the last check. Called after submitting work.
  ///
  /// # Errors
  /// [`RenderError::Gpu`] carrying wgpu's message.
  pub fn check_errors(&self) -> Result<(), RenderError> {
    self.uncaptured_errors.check()
  }

  /// Block until everything submitted so far has finished on the GPU, running the callbacks
  /// that became ready. For screenshots and unattended benches; a window's frame loop uses
  /// [`Gpu::poll`], which does not block.
  ///
  /// # Errors
  /// [`RenderError::GpuWait`] when the GPU has not finished within the wait limit.
  pub fn wait(&self) -> Result<(), RenderError> {
    wait_for_gpu(&self.device)
  }

  /// Run the callbacks of work that has already finished, without waiting for the rest. A
  /// window's frame loop calls this once a frame.
  ///
  /// # Errors
  /// [`RenderError::GpuWait`] if wgpu refuses the poll.
  pub fn poll(&self) -> Result<(), RenderError> {
    self
      .device
      .poll(wgpu::PollType::Poll)
      .map(|_status| ())
      .map_err(RenderError::GpuWait)
  }

  /// The longest side a texture may have on this GPU, in pixels.
  pub(crate) fn longest_texture_side(&self) -> u32 {
    self.device.limits().max_texture_dimension_2d
  }

  /// The name of the graphics API in use, as a player knows it: what the readout's frame
  /// line ends with, as the browser version's ends with `WebGPU` or `WebGL 2`.
  #[must_use]
  pub fn backend_name(&self) -> &'static str {
    match self.adapter.get_info().backend {
      wgpu::Backend::Metal => "Metal",
      wgpu::Backend::Vulkan => "Vulkan",
      wgpu::Backend::Dx12 => "DirectX 12",
      wgpu::Backend::Gl => "OpenGL",
      wgpu::Backend::BrowserWebGpu => "WebGPU",
      wgpu::Backend::Noop => "no GPU",
    }
  }

  /// One line naming the adapter, the backend and whether pass times can be measured.
  #[must_use]
  pub fn describe(&self) -> String {
    let info = self.adapter.get_info();

    format!(
      "{} ({:?}, {:?}), GPU pass timing {}",
      info.name,
      info.backend,
      info.device_type,
      if self.timestamp_queries {
        "available"
      } else {
        "unavailable"
      }
    )
  }
}
