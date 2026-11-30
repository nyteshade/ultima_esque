//! The frame's lamps and rooms on the GPU.

use super::lamp::Lamp;
use super::lit_room::LitRoom;
use crate::narrow::narrow;

/// The most lamps one frame lights with: the nearest to the camera. A tap room has a
/// dozen and a street at night a lamp every few houses; sixty-four reach well past the
/// rooms in sight, and every pixel looks at each of them, so the list is kept short.
pub const MOST_LAMPS: usize = 64;

/// The most lamps out of doors one frame lights with: the street lamps, the carried
/// lanterns and the lit windows together. A town square at night has hundreds of lit
/// windows in sight, and every pixel looks at each lamp, so the street takes half the list
/// and the rooms near the camera keep the other half.
pub const MOST_OUTDOOR_LAMPS: usize = MOST_LAMPS / 2;

/// The most rooms one frame gives their own light: the nearest to the camera. A house
/// has two to six; thirty-two take in the buildings round a street. A room further off,
/// seen through a window, is lit as out of doors.
pub const MOST_ROOMS: usize = 32;

/// One lamp as the shaders read it (`Lamp` in frame.wgsl).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct GpuLamp {
  /// xyz: where it is, relative to the camera's place on the map. w: its reach, meters.
  at_reach: [f32; 4],
  /// rgb: its colour times its strength over pi, what a matt white surface facing it one
  /// meter off sends back before it falls off. w: the power its light falls off by.
  light_decay: [f32; 4],
  /// x: the room it lights, as a place in the rooms, or -1 out of doors. y: the radius of
  /// its source, in meters. z, w: the width and height of its flame, in meters, 0 for none.
  room: [f32; 4],
  /// xyz: the way it shines, of length one, for a light that shines one way
  /// (`Lamp::facing`). w: 1 for such a light, 0 for one that shines all round.
  facing: [f32; 4],
}

/// One room as the shaders read it (`Room` in frame.wgsl).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct GpuRoom {
  /// xyz: its middle, relative to the camera's place on the map. w: where its lamps begin
  /// in the lamps.
  middle: [f32; 4],
  /// xy: its own width's direction, as east and south parts; zw: its own depth's.
  axes: [f32; 4],
  /// xyz: half its width, height and depth, in meters. w: how many lamps it has.
  half: [f32; 4],
  /// x: how thick its walls are, in meters. y: how much of its full light all round it
  /// has, 0-1. zw are unused.
  wall: [f32; 4],
}

/// The frame's lamps and rooms, in the two storage buffers group 0 of every picture's
/// pipeline carries (`FrameUniform`); how many of each there are goes with the frame's
/// values.
pub(crate) struct LightList {
  /// The lamps, room for [`MOST_LAMPS`].
  pub(crate) lamps: wgpu::Buffer,
  /// The rooms, room for [`MOST_ROOMS`].
  pub(crate) rooms: wgpu::Buffer,
}

/// A storage buffer for `count` items of `T`.
fn storage<T>(device: &wgpu::Device, label: &str, count: usize) -> wgpu::Buffer {
  device.create_buffer(&wgpu::BufferDescriptor {
    label: Some(label),
    size: (count * size_of::<T>()) as wgpu::BufferAddress,
    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  })
}

impl LightList {
  /// An empty list.
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      lamps: storage::<GpuLamp>(device, "lamps", MOST_LAMPS),
      rooms: storage::<GpuRoom>(device, "rooms", MOST_ROOMS),
    }
  }

  /// Sends this frame's `lamps` and `rooms` to the GPU, placed relative to the camera's
  /// place on the map (`place`, meters east and south) on a map `map_meters` wide and deep.
  /// Past [`MOST_LAMPS`] and [`MOST_ROOMS`] the rest are left out: the caller lists the
  /// nearest first. A lamp whose room was left out is left out with it.
  ///
  /// The lamps are sent grouped by room, every room's lamps together and the lamps out of
  /// doors last, and every room is told where its own begin and how many it has: a point in
  /// a room looks only at its room's lamps, and a point out of doors only at the street's.
  /// Returns how many lamps and rooms were sent, then where the lamps out of doors begin and
  /// how many there are, for the frame's values.
  pub(crate) fn write(
    &self,
    queue: &wgpu::Queue,
    place: [f64; 2],
    map_meters: (f64, f64),
    lamps: &[Lamp],
    rooms: &[LitRoom],
  ) -> [u32; 4] {
    let relative = |at: [f64; 3]| {
      [
        narrow(world::wrap::nearest_wrapped_delta(
          at[0],
          place[0],
          map_meters.0,
        )),
        narrow(at[1]),
        narrow(world::wrap::nearest_wrapped_delta(
          at[2],
          place[1],
          map_meters.1,
        )),
      ]
    };
    let mut gpu_rooms = [<GpuRoom as bytemuck::Zeroable>::zeroed(); MOST_ROOMS];
    let mut gpu_lamps = [<GpuLamp as bytemuck::Zeroable>::zeroed(); MOST_LAMPS];
    let kept_rooms = rooms.len().min(MOST_ROOMS);
    // The lamps out of doors are kept before any room's: a point out of doors looks only at
    // them, so a room the street cannot see must never crowd the street's own light out of
    // the list. Among those, a lit window's light yields to a street lamp or a carried
    // lantern: the caller lists the nearest first, so the windows kept are the nearest.
    let listed: Vec<&Lamp> = lamps
      .iter()
      .filter(|lamp| lamp.room.is_none_or(|room| room < kept_rooms))
      .collect();
    let (outdoors, indoors): (Vec<&Lamp>, Vec<&Lamp>) =
      listed.into_iter().partition(|lamp| lamp.room.is_none());
    let (windows, way): (Vec<&Lamp>, Vec<&Lamp>) =
      outdoors.into_iter().partition(|lamp| lamp.window);
    let mut kept_lamps: Vec<&Lamp> = way.into_iter().take(MOST_OUTDOOR_LAMPS).collect();
    let left = MOST_OUTDOOR_LAMPS - kept_lamps.len();

    kept_lamps.extend(windows.into_iter().take(left));
    let left = MOST_LAMPS - kept_lamps.len();

    kept_lamps.extend(indoors.into_iter().take(left));
    // Grouped by room, out of doors last; a sort that keeps the order within a room.
    kept_lamps.sort_by_key(|lamp| (lamp.room.unwrap_or(MOST_ROOMS), lamp.window));

    // Where each room's lamps begin and how many it has, the rooms out of doors last.
    let mut spans = [(0_usize, 0_usize); MOST_ROOMS + 1];

    for (place, lamp) in kept_lamps.iter().enumerate() {
      let span = &mut spans[lamp.room.unwrap_or(MOST_ROOMS).min(MOST_ROOMS)];

      if span.1 == 0 {
        span.0 = place;
      }

      span.1 += 1;
    }

    // A place in the lamps is below `MOST_LAMPS`, which a float holds exactly.
    let exact = |count: usize| u16::try_from(count).map_or(0.0, f32::from);

    for (place, (slot, room)) in gpu_rooms.iter_mut().zip(rooms).enumerate() {
      let [x, y, z] = relative(room.middle);
      let (sin, cos) = room.turn.sin_cos();

      // `turned_y` carries +x to (cos, 0, -sin) and +z to (sin, 0, cos).
      let (first, count) = spans[place];

      *slot = GpuRoom {
        middle: [x, y, z, exact(first)],
        axes: [narrow(cos), narrow(-sin), narrow(sin), narrow(cos)],
        half: [
          narrow(room.half[0]),
          narrow(room.half[1]),
          narrow(room.half[2]),
          exact(count),
        ],
        wall: [narrow(room.wall), narrow(room.all_round), 0.0, 0.0],
      };
    }

    for (slot, lamp) in gpu_lamps.iter_mut().zip(&kept_lamps) {
      let [x, y, z] = relative(lamp.at);
      let strength = lamp.power / std::f64::consts::PI;

      *slot = GpuLamp {
        at_reach: [x, y, z, narrow(lamp.reach)],
        light_decay: [
          narrow(lamp.color[0] * strength),
          narrow(lamp.color[1] * strength),
          narrow(lamp.color[2] * strength),
          narrow(lamp.decay),
        ],
        // A room's place is below `MOST_ROOMS`, which a float holds exactly.
        room: [
          lamp
            .room
            .and_then(|room| u16::try_from(room).ok())
            .map_or(-1.0, f32::from),
          narrow(lamp.radius),
          narrow(lamp.flame[0]),
          narrow(lamp.flame[1]),
        ],
        facing: lamp.facing.map_or([0.0; 4], |[x, y, z]| {
          let length = (x * x + y * y + z * z).sqrt().max(f64::MIN_POSITIVE);

          [
            narrow(x / length),
            narrow(y / length),
            narrow(z / length),
            1.0,
          ]
        }),
      };
    }

    queue.write_buffer(&self.rooms, 0, bytemuck::cast_slice(&gpu_rooms));
    queue.write_buffer(&self.lamps, 0, bytemuck::cast_slice(&gpu_lamps));

    // Every count and place is below its list's size.
    let small = |count: usize| u32::try_from(count).unwrap_or(0);
    let (outdoors_first, outdoors_count) = spans[MOST_ROOMS];

    [
      small(kept_lamps.len()),
      small(kept_rooms),
      small(outdoors_first),
      small(outdoors_count),
    ]
  }
}
