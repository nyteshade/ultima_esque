//! The rooms and the lamps round a place, as they stand on the map.

use models::{BuildingPlan, MarkerKind, Vec3, WallRef};
use render::LitRoom;
use rules::interiors::room_light::DAY_IN_INSIDE;

use crate::game_error::GameError;
use crate::land::{Land, Making, Subject};

/// The radius of a small flame's light, in meters: a candle's, a sconce's or a lamp's
/// flame, two or three centimeters across its glow.
const FLAME_SOURCE_RADIUS: f64 = 0.03;

/// How wide and tall the flame in a lantern is, in meters: an oil lamp's wick flame. A
/// street lamp's marker carries no flame of its own, so its light is the glass's.
const LANTERN_FLAME: [f64; 2] = [0.02, 0.05];

/// The radius of the light a flame `size` meters wide and tall gives, in meters: half its
/// widest measure, and never less than [`FLAME_SOURCE_RADIUS`], so that a candle's thin
/// flame still lights its wick's neighbourhood and not a point.
fn source_radius(size: [f64; 2]) -> f64 {
  (size[0].max(size[1]) / 2.0).max(FLAME_SOURCE_RADIUS)
}

/// A room's box reaches this share of its walls' thickness into them: all of it, so that
/// the sides of a doorway or a window's opening, as deep as the wall, are the room's and
/// lit by its light (a keep's walls are thick enough that half left a door's recess lit by
/// the moon); the wall's outside face is still the street's, as the shaders count only a
/// surface that faces into a room as its own (`room_of_surface` in glossy.wgsl).
const INTO_THE_WALLS: f64 = 1.0;

/// What a lamp is, which says how its brightness goes with the hour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum LampKind {
  /// A flame inside a building: a hearth, a candle, a sconce. It wavers, and burns low when
  /// the household sleeps if its building has beds (`fires_fed`).
  Flame {
    /// Which of its building's flames it is, from 0: neighbours waver out of step.
    index: f64,
    /// Whether people sleep in its building.
    sleepers: bool,
  },
  /// A lamp or a fire out of doors, lit after dark (`street_lamp`).
  Street {
    /// Which of the lamps round the place it is, from 0.
    index: f64,
  },
  /// The day coming in at a room's opening (`door_daylight`).
  Day,
}

/// One lamp round a place, before the hour gives it a brightness.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ListedLamp {
  /// Where it is, in meters east, above sea level and south on the map.
  pub(super) at: [f64; 3],
  /// Its colour as the model gives it, three sRGB bytes; the day's is the rule's.
  pub(super) color: [u8; 3],
  /// Its steady strength, as three.js counts it.
  pub(super) power: f64,
  /// What it is.
  pub(super) kind: LampKind,
  /// The room it lights, as a place in the list of rooms, or `None` out of doors.
  pub(super) room: Option<usize>,
  /// How large its source is, as a ball's radius in meters (`render::Lamp::radius`).
  pub(super) radius: f64,
  /// How wide and tall its flame is, in meters, 0 for none (`render::Lamp::flame`).
  pub(super) flame: [f64; 2],
  /// The way it shines, on the map, for the day at an opening; `None` for a light that
  /// shines all round (`render::Lamp::facing`).
  pub(super) facing: Option<[f64; 3]>,
}

/// One building's rooms on the map, and how to tell which holds a point.
struct PlacedBuilding<'plan> {
  /// The plan.
  plan: &'plan BuildingPlan,
  /// Its origin on the map, in meters east, above sea level and south.
  origin: Vec3,
  /// How it is turned about the vertical, in radians.
  turn: f64,
}

impl PlacedBuilding<'_> {
  /// A point on the map in the building's own frame.
  fn local(&self, at: [f64; 3]) -> Vec3 {
    (Vec3::new(at[0], at[1], at[2]) - self.origin).turned_y(-self.turn)
  }

  /// A point of the building's own frame on the map.
  fn placed(&self, at: Vec3) -> [f64; 3] {
    let on_map = at.turned_y(self.turn) + self.origin;

    [on_map.x, on_map.y, on_map.z]
  }

  /// Which of the plan's rooms holds the building's own point `local`, if any: the room of
  /// that storey whose floor it is over, reaching as far into its walls as its lit box does
  /// (`INTO_THE_WALLS`), so that a lamp hung on a wall, whose light comes from at or just
  /// inside the wall's face, is the room's and not taken for a lamp of the street.
  fn room_holding(&self, local: Vec3) -> Option<usize> {
    let plan = self.plan;
    let into = plan.wall_thickness * INTO_THE_WALLS;

    plan.rooms.iter().position(|room| {
      let floor = plan.floor_level(room.storey);

      local.y >= floor - into
        && local.y <= floor + plan.headroom(room.storey) + into
        && (room.west - into..=room.east + into).contains(&local.x)
        && (room.north - into..=room.south + into).contains(&local.z)
    })
  }
}

/// The rooms of every building within `reach` meters of (`x`, `z`) on `land`'s map, the
/// nearest first, with the lamps that light them and those out of doors; at most `most`
/// rooms are kept, and a lamp of a room left out is left out with it. Only what the chunk
/// builder's threads have built is listed (`Making::OnlyBuilt`); the last part of the
/// answer is false when something was left out for that, to be listed again soon.
///
/// # Errors
///
/// [`GameError::Render`] when a settlement cannot be fitted to its ground.
pub(super) fn listed_lights(
  land: &Land,
  (x, z): (f64, f64),
  reach: f64,
  most: usize,
) -> Result<ListedLights, GameError> {
  let tile = land.world().manifest.tile_size_meters;
  // Each room's distance from the camera, the room, and the area of its openings in
  // outside walls, square meters.
  let mut rooms: Vec<(f64, LitRoom, f64)> = Vec::new();
  let mut lamps: Vec<(f64, ListedLamp, Option<usize>)> = Vec::new();
  let markers = land.markers_near_by(x / tile, z / tile, reach, Making::OnlyBuilt)?;
  let sites = land.sites_near_by(x, z, reach, Making::OnlyBuilt)?;
  let whole = markers.whole && sites.whole;
  let markers = markers.items;
  let mut street = 0.0;

  for near in sites.items {
    for (standing, stood) in near.site.standings.iter().enumerate() {
      let Subject::Building { plan, .. } = &stood.subject else {
        continue;
      };
      let building = PlacedBuilding {
        plan,
        origin: Vec3::new(stood.x + near.shift.0, stood.y, stood.z + near.shift.1),
        turn: stood.turn,
      };
      let first_room = rooms.len();
      let into = plan.wall_thickness * INTO_THE_WALLS;

      for room in &plan.rooms {
        let floor = plan.floor_level(room.storey);
        let headroom = plan.headroom(room.storey);
        let middle = building.placed(Vec3::new(
          (room.west + room.east) / 2.0,
          floor + headroom / 2.0,
          (room.north + room.south) / 2.0,
        ));
        let away = (middle[0] - x).hypot(middle[2] - z);

        rooms.push((
          away,
          LitRoom {
            middle,
            half: [
              room.width() / 2.0 + into,
              headroom / 2.0 + into,
              (room.south - room.north) / 2.0 + into,
            ],
            turn: stood.turn,
            wall: plan.wall_thickness,
            all_round: 1.0,
          },
          0.0,
        ));
      }

      let sleepers = markers.iter().any(|marker| {
        marker.landmark == near.site.index
          && marker.standing == standing
          && marker.kind == MarkerKind::Bed
      });
      let mut flame = 0.0;

      for marker in markers
        .iter()
        .filter(|marker| marker.landmark == near.site.index && marker.standing == standing)
      {
        let MarkerKind::Light {
          color,
          power,
          flame: size,
        } = marker.kind
        else {
          continue;
        };
        let Some(room) = building.room_holding(building.local(marker.at)) else {
          continue;
        };
        let away = (marker.at[0] - x).hypot(marker.at[2] - z);

        lamps.push((
          away,
          ListedLamp {
            at: marker.at,
            color,
            power,
            kind: LampKind::Flame {
              index: flame,
              sleepers,
            },
            room: None,
            radius: source_radius(size),
            flame: size,
            facing: None,
          },
          Some(first_room + room),
        ));
        flame += 1.0;
      }

      let openings = day_at_openings(&building, first_room, x, z, &mut lamps);

      for (listed, area) in rooms[first_room..].iter_mut().zip(openings) {
        listed.2 = area;
      }
    }
  }

  // The lamps out of doors: every light no room holds.
  for marker in &markers {
    let MarkerKind::Light {
      color,
      power,
      flame: size,
    } = marker.kind
    else {
      continue;
    };
    let indoors = lamps.iter().any(|(_, lamp, _)| lamp.at == marker.at);

    if !indoors {
      // A street lamp's marker carries no flame of its own: its light is the glass's.
      let flame = if size[0] > 0.0 && size[1] > 0.0 {
        size
      } else {
        LANTERN_FLAME
      };

      lamps.push((
        (marker.at[0] - x).hypot(marker.at[2] - z),
        ListedLamp {
          at: marker.at,
          color,
          power,
          kind: LampKind::Street { index: street },
          room: None,
          radius: source_radius(flame),
          flame,
          facing: None,
        },
        None,
      ));
      street += 1.0;
    }
  }

  // The nearest rooms are kept; each lamp is told its room's place among them.
  let mut order: Vec<usize> = (0..rooms.len()).collect();

  order.sort_by(|a, b| rooms[*a].0.total_cmp(&rooms[*b].0));
  order.truncate(most);

  let mut place_of = vec![None; rooms.len()];

  for (kept, at) in order.iter().enumerate() {
    place_of[*at] = Some(kept);
  }

  lamps.sort_by(|a, b| a.0.total_cmp(&b.0));

  let lamps = lamps
    .into_iter()
    .filter_map(|(_, lamp, room)| match room {
      None => Some(lamp),
      Some(room) => place_of
        .get(room)
        .copied()
        .flatten()
        .map(|kept| ListedLamp {
          room: Some(kept),
          ..lamp
        }),
    })
    .collect();

  Ok(ListedLights {
    openings: order.iter().map(|&at| rooms[at].2).collect(),
    rooms: order.into_iter().map(|at| rooms[at].1).collect(),
    lamps,
    whole,
  })
}

/// What [`listed_lights`] lists.
pub(super) struct ListedLights {
  /// The nearest rooms, the nearest first.
  pub(super) rooms: Vec<LitRoom>,
  /// The area of each room's windows and doors in its outside walls, in square meters:
  /// what lets the day in.
  pub(super) openings: Vec<f64>,
  /// The lamps, the nearest first, each naming its room's place among `rooms`.
  pub(super) lamps: Vec<ListedLamp>,
  /// False when something was not built yet and was left out, to be listed again soon.
  pub(super) whole: bool,
}

/// Adds the day coming in at each room's largest opening in an outside wall: a lamp
/// [`DAY_IN_INSIDE`] in from it and level with its middle, much as the browser
/// version hangs one inside a room's door. `first_room` is the place of the building's
/// first room in the list being made; distances are from (`x`, `z`). Answers the area of
/// every room's openings in its outside walls, square meters, room by room as the plan
/// lists them.
fn day_at_openings(
  building: &PlacedBuilding<'_>,
  first_room: usize,
  x: f64,
  z: f64,
  lamps: &mut Vec<(f64, ListedLamp, Option<usize>)>,
) -> Vec<f64> {
  let plan = building.plan;
  let mut largest: Vec<Option<(f64, Vec3, f64, Vec3)>> = vec![None; plan.rooms.len()];
  let mut areas = vec![0.0; plan.rooms.len()];

  for opening in plan
    .openings
    .iter()
    .filter(|opening| !matches!(opening.wall, WallRef::Partition(_)))
  {
    let Some(frame) = plan.opening_frame(opening) else {
      continue;
    };
    let inward = frame.z * -(plan.wall_thickness / 2.0 + DAY_IN_INSIDE);
    // The day comes in through the whole opening, so its light hangs level with the
    // opening's middle. The browser version's height
    // (`rules::interiors::room_light::DAY_IN_HEIGHT`) is for its own rooms; in a cottage it
    // put the light a hand under the ceiling, which it burnt to a bright spot.
    let middle = opening.sill + opening.height / 2.0;
    let at = frame.origin
      + inward
      + Vec3::Y * (plan.floor_level(opening.storey) + middle - frame.origin.y);
    let Some(room) = building.room_holding(at) else {
      continue;
    };
    let size = opening.width * opening.height;

    if let Some(area) = areas.get_mut(room) {
      *area += size;
    }

    if let Some(slot) = largest.get_mut(room)
      && slot.is_none_or(|(kept, _, _, _)| size > kept)
    {
      // The day comes in through the whole opening: a source as wide as its narrower side.
      *slot = Some((size, at, opening.width.min(opening.height) / 2.0, -frame.z));
    }
  }

  for (room, chosen) in largest.into_iter().enumerate() {
    let Some((_, at, radius, into_room)) = chosen else {
      continue;
    };
    // The way into the room, turned onto the map as the building is.
    let [way_x, way_y, way_z] = building.placed(at + into_room);
    let at = building.placed(at);
    let facing = [way_x - at[0], way_y - at[1], way_z - at[2]];

    lamps.push((
      (at[0] - x).hypot(at[2] - z),
      ListedLamp {
        at,
        color: rules::interiors::room_light::DAY_IN_COLOR,
        power: 0.0,
        kind: LampKind::Day,
        room: None,
        radius,
        flame: [0.0; 2],
        facing: Some(facing),
      },
      Some(first_room + room),
    ));
  }

  areas
}
