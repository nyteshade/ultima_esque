//! A vertex buffer of instances that changes every frame.

use crate::gpu::Gpu;

/// The instances one frame draws of something there may be none or many of: rings on the
/// water, bubbles in it, the ovals of the gates (`crate::gate`). The buffer is made as large as it has ever had to be, so no frame
/// is asked to hold more than it can.
pub(crate) struct InstanceBuffer {
  /// What the buffer is called in a graphics debugger.
  label: &'static str,
  /// The instances, as the vertex buffer stores them.
  buffer: wgpu::Buffer,
  /// How many instances the buffer has room for. At least one, so that it is never empty.
  room: usize,
  /// How many instances this frame draws.
  count: u32,
}

impl InstanceBuffer {
  /// A buffer with room for `room` instances of `T` (at least one), none of them drawn yet.
  pub(crate) fn new<T: bytemuck::Pod>(gpu: &Gpu, label: &'static str, room: usize) -> Self {
    let room = room.max(1);

    Self {
      label,
      buffer: Self::buffer::<T>(gpu, label, room),
      room,
      count: 0,
    }
  }

  /// A vertex buffer with room for `room` instances of `T`.
  fn buffer<T: bytemuck::Pod>(gpu: &Gpu, label: &str, room: usize) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size: (room * size_of::<T>()) as wgpu::BufferAddress,
      usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    })
  }

  /// Sets what this frame draws, making the buffer larger first if `instances` are more
  /// than it has room for.
  pub(crate) fn show<T: bytemuck::Pod>(&mut self, gpu: &Gpu, instances: &[T]) {
    if instances.len() > self.room {
      self.room = instances.len();
      self.buffer = Self::buffer::<T>(gpu, self.label, self.room);
    }

    if !instances.is_empty() {
      gpu
        .queue
        .write_buffer(&self.buffer, 0, bytemuck::cast_slice(instances));
    }

    // More instances than a `u32` counts could not have been allocated.
    self.count = u32::try_from(instances.len()).unwrap_or(u32::MAX);
  }

  /// How many instances this frame draws.
  pub(crate) fn count(&self) -> u32 {
    self.count
  }

  /// The whole buffer, for a pass's instance slot. It is never empty.
  pub(crate) fn slice(&self) -> wgpu::BufferSlice<'_> {
    self.buffer.slice(..)
  }
}
