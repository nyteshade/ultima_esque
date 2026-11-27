//! Group 1 of the weather's pipelines: what they are told each frame, and the aurora's rays.

use rules::daylight::Daylight;
use rules::weather::{RAY_TEXELS, RAYS};

use super::aurora_rays::aurora_ray_texels;
use super::scene_weather::SceneWeather;
use super::weather_values::WeatherValues;
use crate::camera::Camera;
use crate::gpu::Gpu;

/// The WGSL declaration of group 1, for [`crate::shader_source::shader_module`] to put
/// ahead of each of the weather's shaders.
pub(super) const WEATHER_WGSL: &str = include_str!("weather.wgsl");

/// A texel of the aurora's rays: one byte, how much of the curtain's light shows there.
const RAY_CHANNELS: u32 = 1;

/// The uniform the weather's shaders read, with the picture of the aurora's rays and how
/// it is read, as one bind group.
pub(super) struct WeatherGroup {
  /// The layout of the group, for building pipelines.
  pub(super) layout: wgpu::BindGroupLayout,
  /// The group itself, for drawing.
  pub(super) bind_group: wgpu::BindGroup,
  /// The buffer the frame's [`WeatherValues`] are written to.
  buffer: wgpu::Buffer,
}

impl WeatherGroup {
  /// Paints the aurora's rays (`aurora_ray_texels`) and makes the buffer, the layout and
  /// the group.
  pub(super) fn new(gpu: &Gpu) -> Self {
    let device = &gpu.device;
    let size = wgpu::Extent3d {
      width: RAYS,
      height: RAY_TEXELS,
      depth_or_array_layers: 1,
    };
    let rays = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("aurora rays"),
      size,
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::R8Unorm,
      usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
      view_formats: &[],
    });

    // Bytes that do not fill the texture are refused by wgpu and reported, not raised.
    gpu.queue.write_texture(
      wgpu::TexelCopyTextureInfo {
        texture: &rays,
        mip_level: 0,
        origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All,
      },
      &aurora_ray_texels(),
      wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(RAYS * RAY_CHANNELS),
        rows_per_image: Some(RAY_TEXELS),
      },
      size,
    );

    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("aurora sampler"),
      address_mode_u: wgpu::AddressMode::Repeat,
      address_mode_v: wgpu::AddressMode::ClampToEdge,
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      ..Default::default()
    });
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("weather uniform"),
      size: size_of::<WeatherValues>() as wgpu::BufferAddress,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("weather layout"),
      entries: &[
        wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 1,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 2,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
          count: None,
        },
      ],
    });
    let rays_view = rays.create_view(&wgpu::TextureViewDescriptor::default());
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("weather"),
      layout: &layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: buffer.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: wgpu::BindingResource::TextureView(&rays_view),
        },
        wgpu::BindGroupEntry {
          binding: 2,
          resource: wgpu::BindingResource::Sampler(&sampler),
        },
      ],
    });

    Self {
      layout,
      bind_group,
      buffer,
    }
  }

  /// Sends the weather of this frame, seen from `camera` under `daylight`, to the GPU.
  pub(super) fn write(
    &self,
    queue: &wgpu::Queue,
    weather: &SceneWeather<'_>,
    camera: &Camera,
    daylight: &Daylight,
  ) {
    queue.write_buffer(
      &self.buffer,
      0,
      bytemuck::bytes_of(&WeatherValues::of(weather, camera, daylight)),
    );
  }
}
