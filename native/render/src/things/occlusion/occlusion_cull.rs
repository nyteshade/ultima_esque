//! Leaving out of the picture what the last frame's surfaces hid.

use wgpu::util::DeviceExt;

use super::cull_record::CullRecord;
use super::hi_z::HiZ;
use super::seen_from::SeenFrom;
use crate::gpu::Gpu;
use crate::narrow::narrow;
use crate::pass_timer::{FrameTiming, TimedPass, compute_writes_of};
use crate::shader_source::{WgslConstant, shader_module};

/// Threads in one group of the culling shader: 64, a whole number of the 32 an Apple GPU
/// runs together and of the 64 others do.
const GROUP_SIZE: u32 = 64;

/// Words in one set of arguments of an indexed indirect draw: index count, instance count,
/// first index, base vertex and first instance, as wgpu reads them
/// (`wgpu::util::DrawIndexedIndirectArgs`).
pub(crate) const INDIRECT_WORDS: u32 = 5;

/// Where the instance count is among those words.
const INSTANCE_COUNT_WORD: u32 = 1;

/// Bytes in one word.
const WORD_BYTES: u64 = 4;

/// The fewest records and sets of arguments the buffers have room for, so that they are
/// seldom remade: a town's worth.
const FEWEST: usize = 4_096;

/// A buffer of `capacity` items of `item_bytes` each.
fn buffer(
  device: &wgpu::Device,
  label: &str,
  capacity: usize,
  item_bytes: usize,
  usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
  device.create_buffer(&wgpu::BufferDescriptor {
    label: Some(label),
    size: (capacity.max(1) * item_bytes) as wgpu::BufferAddress,
    usage,
    mapped_at_creation: false,
  })
}

/// The view a frame was drawn from and where its place on the map was, to look for the
/// next frame's copies in.
#[derive(Debug, Clone, Copy, PartialEq)]
struct LastView {
  /// The view.
  seen: SeenFrom,
  /// Its place on the map, in meters east and south.
  place: [f64; 2],
  /// The number of the frame it was.
  frame: u32,
}

/// Leaves out of the picture the copies of models that lay wholly behind the last frame's
/// surfaces, on the GPU, before the picture is drawn.
///
/// Every copy chosen for the picture is tested against the farthest-surface picture of the
/// last frame ([`HiZ`]), seen from that frame's view and shifted by how far the camera's
/// place has moved since; those kept are written, draw by draw, into a buffer of kept
/// copies, and each draw's count of copies is counted on the GPU, so the draws are made
/// with the counts the GPU leaves (`draw_indexed_indirect`). What the last frame did not
/// see (behind the camera, off its picture, or in a first frame) is never left out; what
/// comes into sight from behind a surface that moved away shows a frame late.
pub(crate) struct OcclusionCull {
  /// The culling shader.
  pipeline: wgpu::ComputePipeline,
  /// Its group's layout.
  layout: wgpu::BindGroupLayout,
  /// The view the farthest-surface picture holds, as the shader reads it.
  seen_from: wgpu::Buffer,
  /// This frame's records.
  records: wgpu::Buffer,
  /// How many records `records` has room for.
  records_room: usize,
  /// The kept copies, each draw's run where the chosen ones were.
  pub(crate) kept: wgpu::Buffer,
  /// How many copies `kept` has room for.
  kept_room: usize,
  /// Two sets of draw arguments per culled draw.
  pub(crate) draws: wgpu::Buffer,
  /// How many culled draws `draws` has room for.
  draws_room: usize,
  /// This frame's group, made when the frame's buffers are known.
  group: Option<wgpu::BindGroup>,
  /// How many records this frame has.
  count: u32,
  /// The farthest surface of the last frame drawn.
  pub(crate) hi_z: HiZ,
  /// The view of the last frame prepared.
  last: Option<LastView>,
  /// The number of the frame being prepared.
  frame: u32,
}

impl OcclusionCull {
  /// The shader and the buffers, for a picture `size` pixels whose depth is `depth`.
  pub(crate) fn new(device: &wgpu::Device, depth: &wgpu::TextureView, size: (u32, u32)) -> Self {
    let shader = shader_module(
      device,
      "culling shader",
      &[
        WgslConstant::U32("CULL_GROUP_SIZE", GROUP_SIZE),
        WgslConstant::U32("INDIRECT_WORDS", INDIRECT_WORDS),
        WgslConstant::U32("INSTANCE_COUNT_WORD", INSTANCE_COUNT_WORD),
      ],
      &[include_str!("cull.wgsl")],
    );
    let storage = |binding, read_only| wgpu::BindGroupLayoutEntry {
      binding,
      visibility: wgpu::ShaderStages::COMPUTE,
      ty: wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only },
        has_dynamic_offset: false,
        min_binding_size: None,
      },
      count: None,
    };
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("culling layout"),
      entries: &[
        wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::COMPUTE,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
          },
          count: None,
        },
        storage(1, true),
        storage(2, true),
        storage(3, false),
        storage(4, false),
        wgpu::BindGroupLayoutEntry {
          binding: 5,
          visibility: wgpu::ShaderStages::COMPUTE,
          ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
          },
          count: None,
        },
      ],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("culling pipeline layout"),
      bind_group_layouts: &[Some(&layout)],
      immediate_size: 0,
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
      label: Some("culling pipeline"),
      layout: Some(&pipeline_layout),
      module: &shader,
      entry_point: Some("main"),
      compilation_options: wgpu::PipelineCompilationOptions::default(),
      cache: None,
    });
    let seen_from = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
      label: Some("culling view"),
      contents: bytemuck::bytes_of(&<SeenFrom as bytemuck::Zeroable>::zeroed()),
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });

    Self {
      pipeline,
      layout,
      seen_from,
      records: Self::records_buffer(device, FEWEST),
      records_room: FEWEST,
      kept: Self::kept_buffer(device, FEWEST),
      kept_room: FEWEST,
      draws: Self::draws_buffer(device, FEWEST),
      draws_room: FEWEST,
      group: None,
      count: 0,
      hi_z: HiZ::new(device, depth, size),
      last: None,
      frame: 0,
    }
  }

  /// A buffer for `room` records.
  fn records_buffer(device: &wgpu::Device, room: usize) -> wgpu::Buffer {
    buffer(
      device,
      "culling records",
      room,
      size_of::<CullRecord>(),
      wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
    )
  }

  /// A buffer for `room` kept copies, drawn from as instances.
  fn kept_buffer(device: &wgpu::Device, room: usize) -> wgpu::Buffer {
    buffer(
      device,
      "kept thing instances",
      room,
      size_of::<crate::things::thing_instance::ThingInstance>(),
      wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::VERTEX,
    )
  }

  /// A buffer for the arguments of `room` culled draws, two sets each.
  fn draws_buffer(device: &wgpu::Device, room: usize) -> wgpu::Buffer {
    buffer(
      device,
      "culled draw arguments",
      room * 2,
      (INDIRECT_WORDS as usize) * size_of::<u32>(),
      // Read back by a bench to count what was kept (`ThingsRenderer::kept_after_culling`).
      wgpu::BufferUsages::STORAGE
        | wgpu::BufferUsages::INDIRECT
        | wgpu::BufferUsages::COPY_DST
        | wgpu::BufferUsages::COPY_SRC,
    )
  }

  /// Where the arguments of culled draw `slot` are in [`OcclusionCull::draws`], in bytes:
  /// its closed part's, or its thin part's when `sheets`.
  pub(crate) fn arguments_at(slot: u32, sheets: bool) -> u64 {
    (u64::from(slot) * 2 + u64::from(sheets)) * u64::from(INDIRECT_WORDS) * WORD_BYTES
  }

  /// Follows the picture to a new size and a new depth buffer.
  pub(crate) fn resize(
    &mut self,
    device: &wgpu::Device,
    depth: &wgpu::TextureView,
    size: (u32, u32),
  ) {
    self.hi_z.resize(device, depth, size);
    self.last = None;
  }

  /// Gets this frame's culling ready: `records` are the copies chosen for the picture,
  /// `arguments` two sets of draw arguments per culled draw with no copies counted,
  /// `chosen` the buffer of chosen copies (`chosen_room` of them), `seen` this frame's view
  /// and `place` its place on the map, `map_meters` the map's width and depth.
  #[expect(
    clippy::too_many_arguments,
    reason = "one frame's culling is told everything it is drawn from at once"
  )]
  pub(crate) fn prepare(
    &mut self,
    gpu: &Gpu,
    records: &[CullRecord],
    arguments: &[[u32; INDIRECT_WORDS as usize]],
    chosen: &wgpu::Buffer,
    chosen_room: usize,
    seen: SeenFrom,
    place: [f64; 2],
    map_meters: (f64, f64),
  ) {
    let device = &gpu.device;

    self.frame = self.frame.wrapping_add(1).max(1);

    if records.len() > self.records_room {
      self.records_room = records.len().next_power_of_two();
      self.records = Self::records_buffer(device, self.records_room);
    }

    if chosen_room > self.kept_room {
      self.kept_room = chosen_room;
      self.kept = Self::kept_buffer(device, self.kept_room);
    }

    if arguments.len() > self.draws_room * 2 {
      self.draws_room = arguments.len().div_ceil(2).next_power_of_two();
      self.draws = Self::draws_buffer(device, self.draws_room);
    }

    let built = self
      .hi_z
      .built_frame
      .load(std::sync::atomic::Ordering::Relaxed);
    let mut from = match self.last {
      Some(last) if last.frame == built && built != 0 => {
        let shift = |axis: usize, size: f64| {
          narrow(world::wrap::nearest_wrapped_delta(
            place[axis],
            last.place[axis],
            size,
          ))
        };
        let mut from = last.seen;

        from.shift_size = [
          shift(0, map_meters.0),
          shift(1, map_meters.1),
          narrow(f64::from(self.hi_z.size.0)),
          narrow(f64::from(self.hi_z.size.1)),
        ];
        from.lens[3] = 1.0;

        from
      }
      _ => seen,
    };

    // A frame has far fewer than 2^32 copies.
    self.count = u32::try_from(records.len()).unwrap_or(u32::MAX);
    from.counts = [self.hi_z.sizes, self.count, 0, 0];
    self.last = Some(LastView {
      seen,
      place,
      frame: self.frame,
    });
    gpu
      .queue
      .write_buffer(&self.seen_from, 0, bytemuck::bytes_of(&from));

    if records.is_empty() {
      self.group = None;

      return;
    }

    gpu
      .queue
      .write_buffer(&self.records, 0, bytemuck::cast_slice(records));
    gpu
      .queue
      .write_buffer(&self.draws, 0, bytemuck::cast_slice(arguments));
    self.group = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("culling group"),
      layout: &self.layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: self.seen_from.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: self.records.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
          binding: 2,
          resource: chosen.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
          binding: 3,
          resource: self.kept.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
          binding: 4,
          resource: self.draws.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
          binding: 5,
          resource: wgpu::BindingResource::TextureView(&self.hi_z.view),
        },
      ],
    }));
  }

  /// Records the culling of this frame's copies, before the picture is drawn.
  pub(crate) fn dispatch(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    timing: Option<&FrameTiming<'_>>,
  ) {
    let Some(group) = &self.group else {
      return;
    };
    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
      label: Some("culling pass"),
      timestamp_writes: compute_writes_of(timing, TimedPass::Cull),
    });

    pass.set_pipeline(&self.pipeline);
    pass.set_bind_group(0, group, &[]);
    pass.dispatch_workgroups(self.count.div_ceil(GROUP_SIZE), 1, 1);
  }

  /// Records the building of the farthest-surface picture from this frame's depth, once
  /// the picture is drawn, for the next frame to cull by.
  pub(crate) fn build_hi_z(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    timing: Option<&FrameTiming<'_>>,
  ) {
    self.hi_z.build(encoder, self.frame, timing);
  }
}
