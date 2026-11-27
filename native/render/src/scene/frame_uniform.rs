//! What every shader of the picture is told each frame, and the bind group that carries it.

use rules::grass::{QUICK_GUST, SLOW_GUST};
use rules::post::{OCCLUSION_RESOLUTION, occlusion_fade};
use rules::weather::SHADOW_SOFT_EDGE;
use world::wrap::wrap_coord;

use super::dfg_table::{dfg_sampler, dfg_texture};
use super::light::Light;
use super::light_list::LightList;
use super::scene_air::SceneAir;
use super::target_shape::TargetShape;
use crate::camera::{Camera, NEAR_METERS};
use crate::flame::FLAME_CLOCK_SECONDS;
use crate::narrow::narrow;
use crate::post::scaled;
use crate::shadow::ShadowMaps;
use crate::things::{FLUTTER_RATE, HEAVE_RATE};
use crate::weather::{CloudMap, SceneWeather, cloud_map_per_meter, cloud_map_place};

/// The WGSL declaration of group 0, for [`crate::shader_source::shader_module`] to put ahead
/// of each shader that reads it.
pub(crate) const FRAME_WGSL: &str = include_str!("frame.wgsl");

/// The WGSL of how much of the sun reaches a point through the shadow maps, to follow
/// [`FRAME_WGSL`] in the shaders of what stands out of doors.
pub(crate) const LIT_WGSL: &str = include_str!("lit.wgsl");

/// The WGSL of how a surface is lit and hazed, to follow [`LIT_WGSL`] in the shaders of the
/// ground, the avatar, the water and what floats in it: the one lighting function. It
/// needs the constants of [`super::gloss_constants`] written ahead of it.
pub(crate) const GLOSSY_WGSL: &str = include_str!("glossy.wgsl");

/// The values of one frame, laid out exactly as the uniform buffer stores them. The fields and
/// their order must match `Frame` in frame.wgsl, where each is described.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct FrameValues {
  /// Takes a point given relative to the camera's place on the map to clip space.
  view_projection: [[f32; 4]; 4],
  /// Unit vector to the right of the view, then an unused 0.
  camera_right: [f32; 4],
  /// Unit vector toward the top of the picture, then an unused 0.
  camera_up: [f32; 4],
  /// Unit vector along the view, then an unused 0.
  camera_forward: [f32; 4],
  /// Where the camera is relative to its own place on the map, then an unused 0.
  camera_position: [f32; 4],
  /// The camera's place on the map, in meters east and south of its north-west corner and
  /// within the map, then two unused 0s.
  place: [f32; 4],
  /// The view's two half-extents and its nearest distance, then an unused 0.
  lens: [f32; 4],
  /// Unit vector from the ground toward the sun, or the moon at night, then an unused 0.
  sun_direction: [f32; 4],
  /// The sun's light off a matt white surface facing it, then an unused 0.
  sun_light: [f32; 4],
  /// The sky's light off one that faces up, then an unused 0.
  sky_light: [f32; 4],
  /// The ground's light off one that faces down, then an unused 0.
  ground_light: [f32; 4],
  /// The colour the distance fades to, then an unused 0.
  haze_color: [f32; 4],
  /// Where the haze begins and is complete, then where soft shadow fades and is gone.
  haze_range: [f32; 4],
  /// The target's width and height in pixels, then those of the smaller picture soft shadow
  /// is worked out in.
  viewport: [f32; 4],
  /// Where the leaves' slow heave and quick flutter are in their waves, in radians, how
  /// hard the wind blows, then an unused 0.
  wind: [f32; 4],
  /// Where the grass's quick and slow gusts are in their waves, in radians, then two
  /// unused 0s.
  gusts: [f32; 4],
  /// The colour of window glass at this hour, then how strongly a lit window glows.
  lamp: [f32; 4],
  /// Where the camera's place lies in the cloud map, then how far a meter east and a
  /// meter south move a lookup across and down it.
  cloud_place: [f32; 4],
  /// How thick cloud must be to show, how thick for its shadow to be full, how much sun a
  /// full shadow takes, and the height of the cloud layer.
  cloud_shade: [f32; 4],
  /// How far a cloud's shadow falls east and south per meter the cloud is above the
  /// point, how wet the ground is, then how much daylight there is, 0–1.
  cloud_reach: [f32; 4],
  /// How many lamps and how many rooms the frame lights with, then where the lamps out of
  /// doors begin in the lamps and how many there are (`LightList::write`).
  lights: [u32; 4],
}

/// The phase of a wave that turns `rate` radians a second, `seconds` in, brought within one
/// turn in doubles: a single-precision float would lose the wave's place within minutes.
fn phase(seconds: f64, rate: f64) -> f32 {
  narrow((seconds * rate).rem_euclid(std::f64::consts::TAU))
}

/// Pads three values to the four floats a WGSL `vec4` holds.
fn padded([x, y, z]: [f64; 3]) -> [f32; 4] {
  [narrow(x), narrow(y), narrow(z), 0.0]
}

/// A buffer binding for a uniform some stages read.
fn uniform_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
  wgpu::BindGroupLayoutEntry {
    binding,
    visibility,
    ty: wgpu::BindingType::Buffer {
      ty: wgpu::BufferBindingType::Uniform,
      has_dynamic_offset: false,
      min_binding_size: None,
    },
    count: None,
  }
}

/// A read-only storage buffer the vertex and fragment stages read: a list of the frame's lamps or
/// rooms.
fn storage_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
  wgpu::BindGroupLayoutEntry {
    binding,
    // The flames are placed from the lamps in their vertex shader (`flame/`).
    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
    ty: wgpu::BindingType::Buffer {
      ty: wgpu::BufferBindingType::Storage { read_only: true },
      has_dynamic_offset: false,
      min_binding_size: None,
    },
    count: None,
  }
}

/// Group 0 of every pipeline that draws the picture: the frame's values, the shadow maps
/// with what reads them, the table a surface with a sheen is lit through, and the cloud map
/// the clouds and their shadows are read from.
pub(crate) struct FrameUniform {
  /// The layout of group 0, for building pipelines.
  pub(crate) layout: wgpu::BindGroupLayout,
  /// Group 0 itself, for drawing.
  pub(crate) bind_group: wgpu::BindGroup,
  /// The buffer the frame's values are written to.
  buffer: wgpu::Buffer,
  /// The map's width and depth, in meters: where the camera's place wraps.
  map_meters: (f64, f64),
}

impl FrameUniform {
  /// Creates the buffer, the layout and the bind group, which also carries `shadows` and
  /// `clouds`, for a map `map_meters` wide and deep.
  pub(crate) fn new(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    shadows: &ShadowMaps,
    clouds: &CloudMap,
    lights: &LightList,
    map_meters: (f64, f64),
  ) -> Self {
    let mirror_shares = dfg_texture(device, queue);
    let mirror_sampler = dfg_sampler(device);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("frame uniform"),
      size: size_of::<FrameValues>() as wgpu::BufferAddress,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("frame layout"),
      entries: &[
        uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
        uniform_entry(1, wgpu::ShaderStages::FRAGMENT),
        wgpu::BindGroupLayoutEntry {
          binding: 2,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Depth,
            view_dimension: wgpu::TextureViewDimension::D2Array,
            multisampled: false,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 3,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 4,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 5,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 6,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 7,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
          count: None,
        },
        storage_entry(8),
        storage_entry(9),
      ],
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("frame"),
      layout: &layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: buffer.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: shadows.uniform.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
          binding: 2,
          resource: wgpu::BindingResource::TextureView(&shadows.all_layers),
        },
        wgpu::BindGroupEntry {
          binding: 3,
          resource: wgpu::BindingResource::Sampler(&shadows.sampler),
        },
        wgpu::BindGroupEntry {
          binding: 4,
          resource: wgpu::BindingResource::TextureView(&mirror_shares),
        },
        wgpu::BindGroupEntry {
          binding: 5,
          resource: wgpu::BindingResource::Sampler(&mirror_sampler),
        },
        wgpu::BindGroupEntry {
          binding: 6,
          resource: wgpu::BindingResource::TextureView(&clouds.view),
        },
        wgpu::BindGroupEntry {
          binding: 7,
          resource: wgpu::BindingResource::Sampler(&clouds.sampler),
        },
        wgpu::BindGroupEntry {
          binding: 8,
          resource: lights.lamps.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
          binding: 9,
          resource: lights.rooms.as_entire_binding(),
        },
      ],
    });

    Self {
      layout,
      bind_group,
      buffer,
      map_meters,
    }
  }

  /// Sends this frame's camera, light, haze, wind, clouds and target size to the GPU, with
  /// the counts of the `lights` it lights with (`LightList::write`). `seconds` is how
  /// long the wind has been blowing: the water's own clock. `screen_per_picture` is how many
  /// of the screen's pixels one of the picture's spans along each side. Returns the
  /// camera's place on the map and the wind as they were sent, for the shadow maps' casters
  /// to be told the same.
  #[expect(
    clippy::too_many_arguments,
    reason = "one frame's values are told everything they are made from at once"
  )]
  pub(crate) fn write(
    &self,
    queue: &wgpu::Queue,
    camera: &Camera,
    air: &SceneAir,
    weather: &SceneWeather<'_>,
    shape: TargetShape,
    seconds: f64,
    lights: [u32; 4],
    screen_per_picture: f64,
  ) -> ([f32; 4], [f32; 4]) {
    let light = Light::under(air);
    let (across, up_and_down) = Camera::half_extents(shape.aspect());
    let (fade_from, fade_gone) = occlusion_fade(&air.fog);
    let (width, depth) = self.map_meters;
    let clouds = &weather.clouds;
    let [cloud_across, cloud_down] = cloud_map_place(
      wrap_coord(camera.east_meters, width),
      wrap_coord(camera.south_meters, depth),
      weather.seconds,
      clouds.tiles,
    );
    let [per_meter_east, per_meter_south] = cloud_map_per_meter(clouds.tiles);
    let [reach_east, reach_south] = clouds.shadow_reach;
    let values = FrameValues {
      view_projection: camera.view_projection(shape.aspect()).to_cols_array_2d(),
      camera_right: padded(camera.right()),
      camera_up: padded(camera.up()),
      camera_forward: padded(camera.forward()),
      camera_position: padded([0.0, camera.height_meters, 0.0]),
      // Brought onto the map here, in doubles, whether or not the camera's own place was:
      // a place many laps out would lose its millimeters as a single-precision float.
      place: padded([
        wrap_coord(camera.east_meters, width),
        wrap_coord(camera.south_meters, depth),
        seconds.rem_euclid(FLAME_CLOCK_SECONDS),
      ]),
      lens: [
        narrow(across),
        narrow(up_and_down),
        narrow(NEAR_METERS),
        narrow(screen_per_picture),
      ],
      sun_direction: padded(air.daylight.light_direction),
      sun_light: padded(light.sun),
      sky_light: padded(light.sky),
      ground_light: padded(light.ground),
      haze_color: padded(air.haze_color),
      haze_range: [
        narrow(air.fog.near_meters),
        narrow(air.fog.far_meters),
        narrow(fade_from),
        narrow(fade_gone),
      ],
      viewport: [
        shape.width,
        shape.height,
        scaled(shape.width, OCCLUSION_RESOLUTION),
        scaled(shape.height, OCCLUSION_RESOLUTION),
      ]
      .map(|pixels| narrow(f64::from(pixels))),
      wind: [
        phase(seconds, HEAVE_RATE),
        phase(seconds, FLUTTER_RATE),
        narrow(air.wind),
        0.0,
      ],
      gusts: [
        phase(seconds, QUICK_GUST[0]),
        phase(seconds, SLOW_GUST[0]),
        0.0,
        0.0,
      ],
      lamp: [
        narrow(air.glass_color[0]),
        narrow(air.glass_color[1]),
        narrow(air.glass_color[2]),
        narrow(air.window_glow),
      ],
      cloud_place: [cloud_across, cloud_down, per_meter_east, per_meter_south].map(narrow),
      cloud_shade: [
        clouds.edge,
        clouds.edge + SHADOW_SOFT_EDGE,
        clouds.shadow_strength,
        clouds.height_meters,
      ]
      .map(narrow),
      cloud_reach: [reach_east, reach_south, weather.wetness, air.daylight.day].map(narrow),
      lights,
    };

    queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(&values));

    (values.place, values.wind)
  }
}
