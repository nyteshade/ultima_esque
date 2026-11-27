//! The farthest surface over every square of the picture, at every size.

use std::sync::atomic::{AtomicU32, Ordering};

use crate::camera::NEAR_METERS;
use crate::narrow::narrow;
use crate::pass_timer::{FrameTiming, TimedPass, compute_writes_of};
use crate::scene::HdrTarget;
use crate::shader_source::{WgslConstant, shader_module};

/// The side of one group of the shaders that build the picture, in texels: 8 by 8 is 64
/// threads, a whole number of the 32 an Apple GPU runs together.
const GROUP_SIDE: u32 = 8;

/// The distance a texel with only sky in it holds, in meters: beyond anything.
const SKY_METERS: f32 = f32::MAX;

/// The format of every size: one 32-bit float a texel, a distance in meters.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

/// What `HiZ::pictures` makes: the texture of every size, each size's group with the
/// size it is dispatched over, how many sizes there are, and the finest's size.
type Pictures = (
  wgpu::TextureView,
  Vec<(wgpu::BindGroup, (u32, u32))>,
  u32,
  (u32, u32),
);

/// The binding of a size being written.
fn storage_entry() -> wgpu::BindGroupLayoutEntry {
  wgpu::BindGroupLayoutEntry {
    binding: 1,
    visibility: wgpu::ShaderStages::COMPUTE,
    ty: wgpu::BindingType::StorageTexture {
      access: wgpu::StorageTextureAccess::WriteOnly,
      format: FORMAT,
      view_dimension: wgpu::TextureViewDimension::D2,
    },
    count: None,
  }
}

/// How many sizes a picture `width` by `height` has, halving (rounding down, as a
/// texture's sizes do) down to one texel.
fn sizes_of(width: u32, height: u32) -> u32 {
  32 - width.max(height).max(1).leading_zeros()
}

/// The farthest-surface picture: for every square of the picture, at every size from half
/// the picture's down to one texel, the greatest distance ahead of the camera of any
/// surface in it, in meters. Built at the end of each frame from that frame's depth, every
/// sample of it, and read at the next to leave out what that frame's surfaces hid
/// (`OcclusionCull`).
pub(crate) struct HiZ {
  /// Builds the finest size from the picture of distances.
  first: wgpu::ComputePipeline,
  /// Builds each coarser size from the one before.
  next: wgpu::ComputePipeline,
  /// The layout of the first pipeline's group 0: the finest size.
  first_layout: wgpu::BindGroupLayout,
  /// The layout of the other pipeline's group 0: the size before and the size.
  layout: wgpu::BindGroupLayout,
  /// The layout of the first pipeline's group 1: the picture's depth.
  depth_layout: wgpu::BindGroupLayout,
  /// Group 1 of the first pipeline, for the depth buffer the picture now has.
  depth_group: wgpu::BindGroup,
  /// Every size, as the culling shader reads it.
  pub(crate) view: wgpu::TextureView,
  /// One group a size: the size before it and the size, or for the finest the size alone.
  steps: Vec<(wgpu::BindGroup, (u32, u32))>,
  /// The finest size's width and height, in texels.
  pub(crate) size: (u32, u32),
  /// How many sizes there are.
  pub(crate) sizes: u32,
  /// The number of the frame whose distances it holds, as `OcclusionCull` counts frames;
  /// 0 when it holds none.
  pub(crate) built_frame: AtomicU32,
}

impl HiZ {
  /// The pipelines, and the picture for a picture `size` pixels whose depth is `depth`.
  pub(crate) fn new(device: &wgpu::Device, depth: &wgpu::TextureView, size: (u32, u32)) -> Self {
    let shader = shader_module(
      device,
      "farthest surface shader",
      &[
        WgslConstant::U32("HI_Z_GROUP_SIDE", GROUP_SIDE),
        WgslConstant::F32("SKY_METERS", SKY_METERS),
        WgslConstant::F32("NEAR_METERS", narrow(NEAR_METERS)),
        WgslConstant::U32("DEPTH_SAMPLES", HdrTarget::SAMPLES),
      ],
      &[include_str!("hi_z.wgsl")],
    );
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("farthest surface layout"),
      entries: &[
        wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::COMPUTE,
          ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
          },
          count: None,
        },
        storage_entry(),
      ],
    });
    let first_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("farthest surface finest layout"),
      entries: &[storage_entry()],
    });
    let depth_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("farthest surface depth layout"),
      entries: &[wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Texture {
          sample_type: wgpu::TextureSampleType::Depth,
          view_dimension: wgpu::TextureViewDimension::D2,
          multisampled: true,
        },
        count: None,
      }],
    });
    let pipeline = |entry: &str, groups: &[Option<&wgpu::BindGroupLayout>]| {
      let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("farthest surface pipeline layout"),
        bind_group_layouts: groups,
        immediate_size: 0,
      });

      device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("farthest surface pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some(entry),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
      })
    };
    let first = pipeline("first", &[Some(&first_layout), Some(&depth_layout)]);
    let next = pipeline("next", &[Some(&layout)]);
    let (view, steps, sizes, finest) = Self::pictures(device, (&first_layout, &layout), size);
    let depth_group = Self::depth_group(device, &depth_layout, depth);

    Self {
      first,
      next,
      first_layout,
      layout,
      depth_layout,
      depth_group,
      view,
      steps,
      size: finest,
      sizes,
      built_frame: AtomicU32::new(0),
    }
  }

  /// Group 1 of the first pipeline: the picture's depth.
  fn depth_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    depth: &wgpu::TextureView,
  ) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("farthest surface depth"),
      layout,
      entries: &[wgpu::BindGroupEntry {
        binding: 0,
        resource: wgpu::BindingResource::TextureView(depth),
      }],
    })
  }

  /// The texture of every size for a picture of `size` pixels, the groups that build each
  /// size from the one before, how many sizes there are and the finest's size: half the
  /// picture's, rounded up, so that every pixel is in a texel.
  fn pictures(
    device: &wgpu::Device,
    (first_layout, layout): (&wgpu::BindGroupLayout, &wgpu::BindGroupLayout),
    (picture_width, picture_height): (u32, u32),
  ) -> Pictures {
    let (width, height) = (
      picture_width.div_ceil(2).max(1),
      picture_height.div_ceil(2).max(1),
    );
    let sizes = sizes_of(width, height);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("farthest surface"),
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
      },
      mip_level_count: sizes,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: FORMAT,
      usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
    });
    let one_size = |level: u32| {
      texture.create_view(&wgpu::TextureViewDescriptor {
        base_mip_level: level,
        mip_level_count: Some(1),
        ..Default::default()
      })
    };
    let mut steps = Vec::new();

    for level in 0..sizes {
      let target = one_size(level);
      let group = if level == 0 {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
          label: Some("farthest surface finest step"),
          layout: first_layout,
          entries: &[wgpu::BindGroupEntry {
            binding: 1,
            resource: wgpu::BindingResource::TextureView(&target),
          }],
        })
      } else {
        let source = one_size(level - 1);

        device.create_bind_group(&wgpu::BindGroupDescriptor {
          label: Some("farthest surface step"),
          layout,
          entries: &[
            wgpu::BindGroupEntry {
              binding: 0,
              resource: wgpu::BindingResource::TextureView(&source),
            },
            wgpu::BindGroupEntry {
              binding: 1,
              resource: wgpu::BindingResource::TextureView(&target),
            },
          ],
        })
      };

      // Each size is half the one before, rounded down, as a texture's sizes are.
      steps.push((group, ((width >> level).max(1), (height >> level).max(1))));
    }

    (
      texture.create_view(&wgpu::TextureViewDescriptor::default()),
      steps,
      sizes,
      (width, height),
    )
  }

  /// Follows the picture to a new size and a new depth buffer.
  pub(crate) fn resize(
    &mut self,
    device: &wgpu::Device,
    depth: &wgpu::TextureView,
    size: (u32, u32),
  ) {
    let (view, steps, sizes, finest) =
      Self::pictures(device, (&self.first_layout, &self.layout), size);

    self.view = view;
    self.steps = steps;
    self.size = finest;
    self.sizes = sizes;
    self.depth_group = Self::depth_group(device, &self.depth_layout, depth);
    self.built_frame.store(0, Ordering::Relaxed);
  }

  /// Records the building of every size from the picture's depth as it stands, and notes
  /// that frame `frame` is what it then holds.
  pub(crate) fn build(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    frame: u32,
    timing: Option<&FrameTiming<'_>>,
  ) {
    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
      label: Some("farthest surface pass"),
      timestamp_writes: compute_writes_of(timing, TimedPass::Depths),
    });

    for (level, (group, (width, height))) in self.steps.iter().enumerate() {
      pass.set_pipeline(if level == 0 { &self.first } else { &self.next });
      pass.set_bind_group(0, group, &[]);

      if level == 0 {
        pass.set_bind_group(1, &self.depth_group, &[]);
      }

      pass.dispatch_workgroups(width.div_ceil(GROUP_SIDE), height.div_ceil(GROUP_SIDE), 1);
    }

    self.built_frame.store(frame, Ordering::Relaxed);
  }
}
