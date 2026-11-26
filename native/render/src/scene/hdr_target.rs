//! The picture before the tone curve: light as it is, brighter than a screen can show.

/// What the ground, the avatar and the sky are drawn into: a picture of half-precision
/// floats, so that the sun can be many times brighter than white paper and the tone curve
/// can bring both onto the screen. It is drawn with several samples a pixel, which are
/// averaged into `resolved` when the last pass ends: that smooths every edge of the ground
/// and the avatar against what is behind them.
pub(crate) struct HdrTarget {
  /// What the passes of the picture attach: several samples a pixel.
  pub(crate) samples: wgpu::TextureView,
  /// The samples averaged, one value a pixel: what the last steps of the frame read.
  pub(crate) resolved: wgpu::TextureView,
}

impl HdrTarget {
  /// The colour format the pipelines of the picture are built for. Sixteen-bit floats hold
  /// light from a millionth of white to sixty thousand times it, can be blended and can be
  /// read with a blending sampler on every backend.
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  /// Samples a pixel. Four is the count every WebGPU backend offers. Measured at 3456x2234
  /// on an M3 Max, every pass that must write the samples out and read them back costs
  /// about 0.16 ms, which is why the ground, the avatar, the sky and the water share one
  /// pass (`Scene::draw`): drawn as four, the flight's frames were 0.47 ms longer.
  pub(crate) const SAMPLES: u32 = 4;

  /// What a pipeline of the picture puts in `multisample`.
  pub(crate) fn multisample() -> wgpu::MultisampleState {
    wgpu::MultisampleState {
      count: Self::SAMPLES,
      ..Default::default()
    }
  }

  /// A picture `width` by `height` pixels. A size of zero or beyond the GPU's limit is
  /// refused by wgpu and reported through the device's error handler.
  pub(crate) fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
    let texture = |label, sample_count, usage| {
      device
        .create_texture(&wgpu::TextureDescriptor {
          label: Some(label),
          size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
          },
          mip_level_count: 1,
          sample_count,
          dimension: wgpu::TextureDimension::D2,
          format: Self::FORMAT,
          usage,
          view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
    };

    Self {
      samples: texture(
        "picture samples",
        Self::SAMPLES,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
      ),
      resolved: texture(
        "picture",
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
      ),
    }
  }
}
