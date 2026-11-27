//! A picture drawn with no window.

use std::path::Path;

use super::submit_frame::{Handing, submit_frame};
use super::warm_up::warm_up;
use crate::gpu::Gpu;
use crate::pass_timer::PassTimer;
use crate::picture::{read_rgba8, write_rgba8_png};
use crate::render_error::RenderError;
use crate::scene::{Scene, TargetShape};

/// A texture to draw into and read back: for screenshots and unattended benches.
pub struct OffscreenTarget {
  /// The picture.
  texture: wgpu::Texture,
  /// What a pass attaches.
  view: wgpu::TextureView,
}

impl OffscreenTarget {
  /// Format of the picture: 8-bit RGBA that encodes to sRGB on write, so the bytes read back
  /// are exactly what a PNG stores.
  const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

  /// A picture `width` by `height` pixels.
  ///
  /// # Errors
  ///
  /// [`RenderError::TargetSize`] when a side is zero or longer than the GPU allows, or
  /// [`RenderError::Gpu`] if wgpu rejected the texture.
  pub fn new(gpu: &Gpu, width: u32, height: u32) -> Result<Self, RenderError> {
    let limit = gpu.longest_texture_side();

    if width == 0 || height == 0 || width > limit || height > limit {
      return Err(RenderError::TargetSize {
        width,
        height,
        limit,
      });
    }

    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
      label: Some("offscreen target"),
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: Self::FORMAT,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
      view_formats: &[],
    });

    gpu.check_errors()?;

    Ok(Self {
      view: texture.create_view(&wgpu::TextureViewDescriptor::default()),
      texture,
    })
  }

  /// The size and format a scene needs to draw into this picture.
  #[must_use]
  pub fn shape(&self) -> TargetShape {
    TargetShape {
      format: Self::FORMAT,
      width: self.texture.width(),
      height: self.texture.height(),
    }
  }

  /// Draws `scene`, as last prepared, into the picture, timing the pass if a `timer` is given.
  /// Returns once the frame is submitted; the GPU may still be drawing it.
  ///
  /// # Errors
  ///
  /// [`RenderError::Gpu`] if wgpu reported an error while drawing.
  pub fn draw(
    &self,
    gpu: &Gpu,
    scene: &Scene,
    timer: Option<&mut PassTimer>,
  ) -> Result<(), RenderError> {
    submit_frame(gpu, scene, &self.view, timer, Handing::Whole);

    gpu.check_errors()
  }

  /// Draws `scene` as [`OffscreenTarget::draw`] does, but hands the GPU one part of the
  /// frame at a time and waits for each before the next, so that each part's time on the
  /// `timer` is its own: on a GPU that overlaps one pass with the next (Apple's), a part's
  /// time in an ordinary frame also holds the end of the part before it. The whole frame
  /// takes longer this way; it is for measuring what each part costs (`--pass-costs`).
  ///
  /// # Errors
  ///
  /// [`RenderError::Gpu`] if wgpu reported an error while drawing.
  pub fn draw_part_by_part(
    &self,
    gpu: &Gpu,
    scene: &Scene,
    timer: Option<&mut PassTimer>,
  ) -> Result<(), RenderError> {
    submit_frame(gpu, scene, &self.view, timer, Handing::PartByPart);

    gpu.check_errors()
  }

  /// Draws `scene`, as last prepared, into the picture a few more times, waiting for the GPU
  /// after each, so that the frames that follow find it up to speed (`WARM_UP_DRAWS`). For a
  /// bench, after its first view and before its first timed frame.
  ///
  /// # Errors
  ///
  /// [`RenderError::GpuWait`], or [`RenderError::Gpu`] if wgpu reported an error.
  pub fn warm_up(&self, gpu: &Gpu, scene: &Scene) -> Result<(), RenderError> {
    warm_up(gpu, scene, &self.view)
  }

  /// Waits for the GPU and reads the picture back: four bytes a pixel (red, green, blue,
  /// opacity, as a PNG stores them), `width * 4` bytes a row, top row first.
  ///
  /// # Errors
  ///
  /// Any error of waiting for the GPU or reading the picture back.
  pub fn read_pixels(&self, gpu: &Gpu) -> Result<Vec<u8>, RenderError> {
    read_rgba8(gpu, &self.texture)
  }

  /// Waits for the GPU and writes the picture as a PNG at `path`.
  ///
  /// # Errors
  ///
  /// Any error of waiting for the GPU or reading the picture back,
  /// [`RenderError::CreateFile`] or [`RenderError::WritePng`].
  pub fn save_png(&self, gpu: &Gpu, path: &Path) -> Result<(), RenderError> {
    let pixels = self.read_pixels(gpu)?;

    write_rgba8_png(path, self.texture.width(), self.texture.height(), &pixels)
  }
}
