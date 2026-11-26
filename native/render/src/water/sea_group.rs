//! What the shaders of the water and of the shore share: the sea of the frame and the
//! painted textures both read.

use rules::textures::{
  CLOUD_SHADE_TEXELS, GROUND_DETAIL_TEXELS, WATER_NORMAL_TEXELS, cloud_shade_pixel,
  ground_detail_pixel, painted, water_normal_pixel,
};

use super::painted_texture::painted_texture;
use super::sea_figures::SeaFigures;
use super::sea_values::SeaValues;
use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::render_error::RenderError;
use crate::scene::{SceneAir, SceneWater};

/// The WGSL declaration of group 1 of the ground's and the water's shaders, for
/// [`crate::shader_source::shader_module`] to put ahead of each.
pub(crate) const SEA_WGSL: &str = include_str!("sea.wgsl");

/// How far a lookup may stretch along the view when a surface is seen at a glance, in
/// texels across for each along. Same value as the `anisotropy = 8` of `paintTexture` in
/// noise-textures.js.
const ANISOTROPY: u16 = 8;

/// Full strength of a byte, for the channel of the wave texture that holds nothing.
const OPAQUE: u8 = u8::MAX;

/// A gray texel's one byte.
const GRAY_CHANNELS: usize = 1;

/// A coloured texel's four bytes.
const COLOR_CHANNELS: usize = 4;

/// Group 1 of the pipelines that draw the ground and the water's surface: what the sea is
/// doing this frame, and the three textures the browser version paints on a canvas (the
/// small waves' tilt, the map of broken patches, the ground's grain), each with its
/// smaller copies and read through one repeating sampler.
pub(crate) struct SeaGroup {
  /// The layout of the group, for building pipelines.
  pub(crate) layout: wgpu::BindGroupLayout,
  /// The group itself, for drawing.
  pub(crate) bind_group: wgpu::BindGroup,
  /// The buffer the frame's [`SeaValues`] are written to.
  buffer: wgpu::Buffer,
}

impl SeaGroup {
  /// Paints the three textures, as `rules::textures` says each texel is, and makes the
  /// buffer, the layout and the group.
  ///
  /// # Errors
  ///
  /// [`RenderError::TextureBytes`] if a painting is not the size its texture is.
  pub(crate) fn new(gpu: &Gpu) -> Result<Self, RenderError> {
    let device = &gpu.device;
    let waves = painted_texture(
      gpu,
      "small waves",
      wgpu::TextureFormat::Rgba8Unorm,
      WATER_NORMAL_TEXELS,
      COLOR_CHANNELS,
      &painted(WATER_NORMAL_TEXELS, |u, v| {
        let [x, y, z] = water_normal_pixel(u, v);

        [x, y, z, OPAQUE]
      }),
    )?;
    let floes = painted_texture(
      gpu,
      "floe map",
      wgpu::TextureFormat::R8Unorm,
      CLOUD_SHADE_TEXELS,
      GRAY_CHANNELS,
      &painted(CLOUD_SHADE_TEXELS, |u, v| [cloud_shade_pixel(u, v)]),
    )?;
    let grain = painted_texture(
      gpu,
      "ground grain",
      wgpu::TextureFormat::R8Unorm,
      GROUND_DETAIL_TEXELS,
      GRAY_CHANNELS,
      &painted(GROUND_DETAIL_TEXELS, |u, v| [ground_detail_pixel(u, v)]),
    )?;
    // Anisotropy needs all three filters to blend, which three.js's defaults do too.
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("sea sampler"),
      address_mode_u: wgpu::AddressMode::Repeat,
      address_mode_v: wgpu::AddressMode::Repeat,
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      mipmap_filter: wgpu::MipmapFilterMode::Linear,
      anisotropy_clamp: ANISOTROPY,
      ..Default::default()
    });
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("sea uniform"),
      size: size_of::<SeaValues>() as wgpu::BufferAddress,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let texture_entry = |binding| wgpu::BindGroupLayoutEntry {
      binding,
      visibility: wgpu::ShaderStages::FRAGMENT,
      ty: wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
      },
      count: None,
    };
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("sea layout"),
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
        texture_entry(1),
        texture_entry(2),
        texture_entry(3),
        wgpu::BindGroupLayoutEntry {
          binding: 4,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
          count: None,
        },
      ],
    });
    let view = |binding, view| wgpu::BindGroupEntry {
      binding,
      resource: wgpu::BindingResource::TextureView(view),
    };
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("sea"),
      layout: &layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: buffer.as_entire_binding(),
        },
        view(1, &waves),
        view(2, &floes),
        view(3, &grain),
        wgpu::BindGroupEntry {
          binding: 4,
          resource: wgpu::BindingResource::Sampler(&sampler),
        },
      ],
    });

    Ok(Self {
      layout,
      bind_group,
      buffer,
    })
  }

  /// Sends this frame's sea to the GPU: `figures`' sea as `water` has it now, seen from
  /// `camera` under `air`.
  pub(crate) fn write(
    &self,
    queue: &wgpu::Queue,
    figures: &SeaFigures,
    water: &SceneWater<'_>,
    camera: &Camera,
    air: &SceneAir,
  ) {
    // The water takes the colour of the air's haze at a glance, from under the sea too:
    // `water.sky.copy(air.haze)` in main.js.
    let values = SeaValues::of(figures, water, camera, air.air.haze);

    queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(&values));
  }
}
