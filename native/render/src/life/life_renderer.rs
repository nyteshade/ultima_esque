//! Living things on the GPU: one draw for each model of each kind at each step of detail,
//! every one of it drawn by instance with its own bones, dyes and pieces.

use glam::{Mat4, Vec3};
use models::{FIELD_OF_VIEW_DEGREES, SCREEN_PIXELS_TALL};
use world::wrap::nearest_wrapped_delta;

use super::life_instance::LifeInstance;
use super::life_pipelines::LifePipelines;
use super::life_store::LifeStore;
use super::living::Living;
use super::rest_matrices::rest_matrices;
use crate::camera::{Camera, Frustum};
use crate::detail::{HazeClarity, ViewScale};
use crate::gpu::Gpu;
use crate::narrow::narrow;
use crate::render_error::RenderError;
use crate::scene::{FrameUniform, TargetShape};
use crate::shadow::{GroundSpan, ShadowMaps};
use rules::fog::Fog;

/// A thing smaller than this on screen, in pixels from head to foot, is not drawn: at two
/// pixels its shape cannot be told (`models::Detail::smallest_shown` works to the same).
const SMALLEST_PIXELS: f64 = 2.0;

/// What the haze leaves of a thing below which it is not drawn: a hundredth.
const LEAST_CLARITY: f64 = 0.01;

/// Only things this near the camera, in metres, are drawn into the shadow maps: past it a
/// person's shadow is under a pixel of the nearest map that reaches so far.
const SHADOW_REACH: f64 = 140.0;

/// How many matrices and instances the buffers are first made to hold; they grow by
/// doubling as a frame needs.
const FIRST_ROOM: usize = 1024;

/// Indices that draw one triangle.
const INDICES_PER_TRIANGLE: u32 = 3;

/// One draw: a rung of a kind and the instances that are drawn with it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Draw {
  /// Where the rung's corners begin.
  base_vertex: i32,
  /// Where its triangles begin, and how many indices they take.
  first_index: u32,
  /// See [`Draw::first_index`].
  index_count: u32,
  /// The instances: the first, and one past the last.
  instances: (u32, u32),
}

/// How generous the meshes are built: `models::Detail::quality`, the stock budget.
const QUALITY: f64 = 1.0;

/// Draws every living thing of a frame.
pub(crate) struct LifeRenderer {
  /// The two pipelines and the layout of group 1.
  pipelines: LifePipelines,
  /// Every kind, uploaded once.
  store: LifeStore,
  /// Every drawn thing's bones, as matrices, written each frame.
  bones: wgpu::Buffer,
  /// Every drawn thing's dyes and pieces, written each frame.
  instances: wgpu::Buffer,
  /// How many matrices and instances the two buffers hold.
  room: (usize, usize),
  /// Group 1: the two buffers.
  bind_group: wgpu::BindGroup,
  /// The draws into the picture, this frame.
  draws: Vec<Draw>,
  /// The draws into the shadow maps, this frame.
  shadow_draws: Vec<Draw>,
  /// The map's width and depth, in metres.
  map_meters: (f64, f64),
  /// How many times farther than built for each rung is kept: the frame's detail setting
  /// (`Scene::set_detail`).
  detail: f64,
}

/// A storage buffer of `bytes` that each frame writes.
fn frame_buffer(gpu: &Gpu, label: &str, bytes: usize) -> wgpu::Buffer {
  gpu.device.create_buffer(&wgpu::BufferDescriptor {
    label: Some(label),
    size: bytes as wgpu::BufferAddress,
    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  })
}

impl LifeRenderer {
  /// Builds every kind at [`QUALITY`], uploads it and makes the pipelines. `map_meters`
  /// is the map's width and depth.
  ///
  /// # Errors
  ///
  /// As `LifeStore::new`.
  pub(crate) fn new(
    gpu: &Gpu,
    frame: &FrameUniform,
    shadows: &ShadowMaps,
    map_meters: (f64, f64),
  ) -> Result<Self, RenderError> {
    let pipelines = LifePipelines::new(gpu, frame, shadows);
    let store = LifeStore::new(gpu, QUALITY)?;
    let bones = frame_buffer(gpu, "living things' bones", FIRST_ROOM * size_of::<Mat4>());
    let instances = frame_buffer(gpu, "living things", FIRST_ROOM * size_of::<LifeInstance>());
    let bind_group = Self::bind(gpu, &pipelines.layout, &bones, &instances);

    Ok(Self {
      pipelines,
      store,
      bones,
      instances,
      room: (FIRST_ROOM, FIRST_ROOM),
      bind_group,
      draws: Vec::new(),
      shadow_draws: Vec::new(),
      map_meters,
      detail: 1.0,
    })
  }

  /// Group 1 over the two buffers.
  fn bind(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    bones: &wgpu::Buffer,
    instances: &wgpu::Buffer,
  ) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("living things' bones and instances"),
      layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: bones.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: instances.as_entire_binding(),
        },
      ],
    })
  }

  /// Gets the living things ready for the next frame: each that may be seen is given the
  /// rung its size on screen calls for, its bones are posed and placed relative to
  /// `camera` at its copy nearest the camera, and the draws are grouped by model and rung.
  /// `seen` is the shape of the picture and the haze it is seen through. Returns how many
  /// triangles they will be drawn from, and `span` widened to hold them.
  pub(crate) fn prepare(
    &mut self,
    gpu: &Gpu,
    camera: &Camera,
    seen: (TargetShape, &Fog),
    living: &[Living],
    span: GroundSpan,
  ) -> (u64, GroundSpan) {
    let (width, depth) = self.map_meters;
    let (shape, fog) = seen;
    let frustum = Frustum::new(camera, shape.aspect());
    let scale = ViewScale::new(
      f64::from(shape.height),
      Camera::field_of_view_radians(shape.aspect()),
    );
    let haze = HazeClarity::of(fog);
    let modelled = ViewScale::new(SCREEN_PIXELS_TALL, FIELD_OF_VIEW_DEGREES.to_radians());
    // A metre at this distance here covers as many pixels as at `farther` times it in the
    // picture the rungs were built for.
    let farther =
      modelled.pixels(1.0, 1.0) / scale.pixels(1.0, 1.0) / self.detail.max(f64::EPSILON);
    // Each drawn thing as (its model, rung, casts a shadow, its matrices, its instance).
    let mut chosen: Vec<(usize, usize, bool, Vec<Mat4>, LifeInstance)> = Vec::new();
    let mut span = span;

    for thing in living {
      let Some((model_number, model)) = self.store.model(thing.kind, thing.variant) else {
        continue;
      };
      let east = nearest_wrapped_delta(thing.at[0], camera.east_meters, width);
      let south = nearest_wrapped_delta(thing.at[2], camera.south_meters, depth);
      let up = thing.at[1] - camera.height_meters;
      let distance = east.hypot(up).hypot(south);
      let size = thing.size.iter().copied().fold(0.0, f64::max);
      let radius = model.extent * size;
      let clarity = haze.at(distance - radius);

      if scale.pixels(radius * 2.0, distance) < SMALLEST_PIXELS
        || clarity < LEAST_CLARITY
        || !frustum.intersects_ball(
          [narrow(east), narrow(thing.at[1]), narrow(south)],
          narrow(radius),
        )
      {
        continue;
      }

      let reference = distance * farther;
      let rung = model
        .rungs
        .iter()
        .rposition(|rung| reference >= rung.from_metres)
        .unwrap_or(0);
      let [heading, pitch, roll] = thing.turn.map(narrow);
      let root =
        Mat4::from_translation(Vec3::new(narrow(east), narrow(thing.at[1]), narrow(south)))
          * Mat4::from_rotation_y(heading)
          * Mat4::from_rotation_x(pitch)
          * Mat4::from_rotation_z(roll)
          * Mat4::from_scale(Vec3::from(thing.size.map(narrow)));
      let matrices: Vec<Mat4> = rest_matrices(&model.bones, &thing.pose)
        .iter()
        .map(|bone| root * *bone)
        .collect();

      span = span.with(thing.at[1] - radius, thing.at[1] + radius);
      chosen.push((
        model_number,
        rung,
        distance < SHADOW_REACH,
        matrices,
        LifeInstance {
          first_bone: 0,
          pieces: thing.pieces,
          spare: [0; 2],
          dyes: thing.dyes.map(|dye| dye.map(narrow)),
        },
      ));
    }

    // Grouped by what draws them, the shadow casters of each group first.
    chosen.sort_by_key(|(model, rung, casts, _, _)| (*model, *rung, !*casts));

    let mut matrices: Vec<[[f32; 4]; 4]> = Vec::new();
    let mut instances: Vec<LifeInstance> = Vec::with_capacity(chosen.len());
    let mut triangles = 0;

    self.draws.clear();
    self.shadow_draws.clear();

    for (model, rung, casts, bones, mut instance) in chosen {
      let Some(stored) = self
        .store
        .models
        .get(model)
        .and_then(|model| model.rungs.get(rung))
      else {
        continue;
      };
      let at = u32::try_from(instances.len()).unwrap_or(u32::MAX);

      instance.first_bone = u32::try_from(matrices.len()).unwrap_or(u32::MAX);
      matrices.extend(bones.iter().map(Mat4::to_cols_array_2d));
      instances.push(instance);
      triangles += u64::from(stored.index_count / INDICES_PER_TRIANGLE);

      let draw = Draw {
        base_vertex: stored.base_vertex,
        first_index: stored.first_index,
        index_count: stored.index_count,
        instances: (at, at + 1),
      };

      for (list, wanted) in [(&mut self.draws, true), (&mut self.shadow_draws, casts)] {
        if !wanted {
          continue;
        }

        match list.last_mut() {
          Some(last)
            if last.first_index == draw.first_index && last.instances.1 == draw.instances.0 =>
          {
            last.instances.1 = draw.instances.1;
          }
          _ => list.push(draw),
        }
      }
    }

    self.write(gpu, &matrices, &instances);

    (triangles, span)
  }

  /// Writes the frame's matrices and instances, growing the buffers first if they are too
  /// small.
  fn write(&mut self, gpu: &Gpu, matrices: &[[[f32; 4]; 4]], instances: &[LifeInstance]) {
    let (bone_room, instance_room) = self.room;

    if matrices.len() > bone_room || instances.len() > instance_room {
      let room = (
        matrices.len().next_power_of_two().max(bone_room),
        instances.len().next_power_of_two().max(instance_room),
      );

      self.bones = frame_buffer(gpu, "living things' bones", room.0 * size_of::<Mat4>());
      self.instances = frame_buffer(gpu, "living things", room.1 * size_of::<LifeInstance>());
      self.bind_group = Self::bind(gpu, &self.pipelines.layout, &self.bones, &self.instances);
      self.room = room;
    }

    if !matrices.is_empty() {
      gpu
        .queue
        .write_buffer(&self.bones, 0, bytemuck::cast_slice(matrices));
      gpu
        .queue
        .write_buffer(&self.instances, 0, bytemuck::cast_slice(instances));
    }
  }

  /// Records `draws` into `pass`, whose pipeline is set.
  fn record(&self, pass: &mut wgpu::RenderPass<'_>, draws: &[Draw]) {
    if draws.is_empty() {
      return;
    }

    pass.set_bind_group(1, &self.bind_group, &[]);
    // `slice(..)` of a whole buffer cannot be out of bounds.
    pass.set_vertex_buffer(0, self.store.vertices.slice(..));
    pass.set_index_buffer(self.store.indices.slice(..), wgpu::IndexFormat::Uint32);

    for draw in draws {
      pass.draw_indexed(
        draw.first_index..draw.first_index + draw.index_count,
        draw.base_vertex,
        draw.instances.0..draw.instances.1,
      );
    }
  }

  /// Sets how far off each rung is kept: 1 where the models were built for, 2 twice as
  /// far, as for everything that stands on the land.
  pub(crate) fn set_detail(&mut self, detail: f64) {
    self.detail = detail;
  }

  /// How many draws the picture takes this frame.
  pub(crate) fn draw_count(&self) -> u32 {
    u32::try_from(self.draws.len()).unwrap_or(u32::MAX)
  }

  /// Draws the frame's living things into `pass`, a shadow map's own pass.
  pub(crate) fn draw_casters(&self, pass: &mut wgpu::RenderPass<'_>) {
    if self.shadow_draws.is_empty() {
      return;
    }

    pass.set_pipeline(&self.pipelines.shadow);
    self.record(pass, &self.shadow_draws);
  }

  /// Draws the frame's living things into `pass`, which must already have the frame's
  /// group bound as group 0.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    if self.draws.is_empty() {
      return;
    }

    pass.set_pipeline(&self.pipelines.picture);
    self.record(pass, &self.draws);
  }
}
