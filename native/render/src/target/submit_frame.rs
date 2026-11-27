//! Record one frame and hand it to the GPU.

use crate::gpu::Gpu;
use crate::pass_timer::PassTimer;
use crate::scene::Scene;

/// How a frame's parts are handed to the GPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Handing {
  /// All at once, as every ordinary frame is: the GPU overlaps one part with the next.
  Whole,
  /// One part at a time, each waited for before the next is recorded, so that each part's
  /// time is its own and not shared with the part it overlapped. For measuring what each
  /// part costs; the frame as a whole is slower this way.
  PartByPart,
}

/// Records `scene`'s passes, the last into `target`, and submits them. With a `timer` each
/// part is timed, unless as many frames as the timer can hold are still on their way; the
/// times are collected from the timer later.
pub(super) fn submit_frame(
  gpu: &Gpu,
  scene: &Scene,
  target: &wgpu::TextureView,
  mut timer: Option<&mut PassTimer>,
  handing: Handing,
) {
  let slot = timer.as_mut().and_then(|timer| timer.reserve(gpu));
  let new_encoder = || {
    gpu
      .device
      .create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("frame"),
      })
  };
  let mut encoder = new_encoder();

  {
    let timing = timer
      .as_deref()
      .zip(slot)
      .and_then(|(timer, slot)| timer.timing(slot));
    // Between two parts: nothing for a whole frame; for one handed part by part, what is
    // recorded so far is submitted and waited for. A wait wgpu refuses is not an error
    // here: the frame then runs on as a whole frame would, and the check after the frame
    // reports anything wgpu found wrong.
    let mut between = |encoder: &mut wgpu::CommandEncoder| {
      if handing == Handing::PartByPart {
        let done = std::mem::replace(encoder, new_encoder());

        gpu.queue.submit([done.finish()]);
        let _refused = gpu.wait();
      }
    };

    scene.draw(&mut encoder, target, timing.as_ref(), &mut between);
  }

  gpu.queue.submit([encoder.finish()]);

  if let Some((timer, slot)) = timer.zip(slot) {
    timer.submitted(gpu, slot);
  }
}
