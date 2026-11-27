//! Record one frame and hand it to the GPU.

use crate::gpu::Gpu;
use crate::pass_timer::PassTimer;
use crate::scene::Scene;

/// Records `scene`'s passes, the last into `target`, and submits them. With a `timer` each
/// part is timed, unless as many frames as the timer can hold are still on their way; the
/// times are collected from the timer later.
pub(super) fn submit_frame(
  gpu: &Gpu,
  scene: &Scene,
  target: &wgpu::TextureView,
  mut timer: Option<&mut PassTimer>,
) {
  let slot = timer.as_mut().and_then(|timer| timer.reserve(gpu));
  let mut encoder = gpu
    .device
    .create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some("frame"),
    });

  {
    let timing = timer
      .as_deref()
      .zip(slot)
      .and_then(|(timer, slot)| timer.timing(slot));

    scene.draw(&mut encoder, target, timing.as_ref());
  }

  gpu.queue.submit([encoder.finish()]);

  if let Some((timer, slot)) = timer.zip(slot) {
    timer.submitted(gpu, slot);
  }
}
