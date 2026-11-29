//! The guests at an inn's tables: who sits in the tap room, and when, as the browser's
//! inn keeps its patrons (`rules::interiors::tap_room`).

use std::collections::BTreeMap;
use std::sync::Arc;

use models::{BuildingKind, LifeKind, Piece, RoomUse, Vec3};
use render::{Living, LivingPose};
use rules::character::{Stance, seated_at};
use rules::interiors::furnishing::Palette;
use rules::interiors::tap_room::{Patron, patrons, present};
use rules::interiors::{HAIR, SKIN, TUNICS};
use world::rng::{Mulberry32, hash_ints};
use world::{Manifest, WorldSampler};

use super::figure_gaits::FigureGaits;
use super::life_moment::LifeMoment;
use super::look::Look;
use crate::land::{Land, Making, Standing, Subject};

/// How far from the camera an inn's tap room is peopled, in metres: the rooms a camera in
/// the street or at a window may see into.
const INN_REACH: f64 = 60.0;

/// Height of the seat a guest sits on, in metres: a bench's, a stool's, a settle's or a
/// chair's seat, all of them the same. Same value as `SEAT_HEIGHT` in
/// `models/src/furniture/piece_extent.rs`.
const SEAT_HEIGHT: f64 = 0.45;

/// Every guest's number starts here, so that their gaits are told apart.
const GUEST_NUMBERS: u64 = 1 << 44;

/// How near a seat a table must stand for a guest to sit at it, in metres: a bench is
/// set 0.55 m from its table's middle and a stool at the bar 1.5 m from the bar's, while
/// a stool by a cask stood on end for a table is 2.2 m from the nearest table.
const AT_A_TABLE: f64 = 1.6;

/// One seat of a tap room, where it is on the map.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seat {
  /// Its middle, in metres east, above sea level and south.
  at: [f64; 3],
  /// Which way a sitter on it faces, in radians about the vertical: toward its table.
  turn: f64,
}

/// One inn's tap room: its seats and the guests who take them.
struct TapRoom {
  /// Every seat in the room, in the plan's order.
  seats: Vec<Seat>,
  /// Who sits here, and when.
  guests: Vec<Patron>,
}

/// The guests of every inn near the camera.
#[derive(Default)]
pub struct TapRoomLife {
  /// Each inn's tap room, by its landmark and its place among the landmark's things.
  inns: BTreeMap<(usize, usize), TapRoom>,
}

/// Whether a piece of furniture is something a guest may sit on.
fn is_seat(piece: Piece) -> bool {
  matches!(
    piece,
    Piece::Bench { .. } | Piece::Stool | Piece::Settle { .. } | Piece::Chair
  )
}

/// Whether a piece of furniture is a table a sitter faces: a trestle table, a hall's long
/// table, or the bar counter, which a drinker at a stool faces as they would a table.
fn is_table(piece: Piece) -> bool {
  matches!(
    piece,
    Piece::Table { .. }
      | Piece::LongTable { .. }
      | Piece::HighTable { .. }
      | Piece::BarCounter { .. }
  )
}

/// A place in a building's own frame, on the map.
fn on_map(stood: &Standing, x: f64, z: f64) -> (f64, f64) {
  let turned = Vec3::new(x, 0.0, z).turned_y(stood.turn);

  (stood.x + turned.x, stood.z + turned.z)
}

/// What a guest of build `girth` wears: the townsfolk's colours, drawn by their own
/// number, so that the same guest looks the same every run.
fn dress(seed: u32, number: u64, girth: f64) -> Look {
  let mut rng = Mulberry32::new(seed);
  let mut pick = |list: &'static [&'static str]| {
    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      clippy::cast_precision_loss,
      reason = "a place in a short list"
    )]
    let at = (rng.next_f64() * list.len() as f64) as usize;

    list.get(at).copied()
  };
  let palette = Palette {
    tunic: pick(&TUNICS),
    hose: pick(&TUNICS),
    hair: pick(&HAIR),
    skin: pick(&SKIN),
    cloak: pick(&TUNICS),
    hat: None,
    skirt: Some(number % 2 == 1),
    girth: Some(girth),
    height: None,
  };

  Look::of_palette(&palette, false, number)
}

impl TapRoomLife {
  /// No inn peopled yet.
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  /// Finds the inns near the camera, lets go of those far behind, and adds each guest who
  /// is in tonight to `living`, seated on a seat of their own and facing their table.
  pub fn step(
    &mut self,
    world: (&Manifest, &WorldSampler<'_>),
    land: &Arc<Land>,
    moment: &LifeMoment,
    gaits: &mut FigureGaits,
    living: &mut Vec<Living>,
  ) {
    let (manifest, _sampler) = world;
    let tile = manifest.tile_size_meters;
    let [cx, _, cz] = moment.camera;
    // Only the inns the chunk builder's threads have laid out: laying one out on the
    // frame's own thread fits every building of its settlement to the ground.
    let markers = land
      .markers_near_by(cx / tile, cz / tile, INN_REACH, Making::OnlyBuilt)
      .map(|found| found.items)
      .unwrap_or_default();
    let mut near: BTreeMap<(usize, usize), ()> = BTreeMap::new();

    for marker in &markers {
      near.insert((marker.landmark, marker.standing), ());
    }

    self.inns.retain(|key, _| near.contains_key(key));

    for key in near.keys() {
      // An inn whose plan the builder has not reached yet has no seats to read: it is
      // looked at again on the next step, and again until its plan is built.
      if self.inns.get(key).is_none_or(|room| room.seats.is_empty()) {
        self.inns.insert(*key, tap_room_of(land, *key));
      }
    }

    for ((landmark, standing), room) in &self.inns {
      for (number, guest) in room.guests.iter().enumerate() {
        if !present(moment.hour, guest.hours) {
          continue;
        }

        let Some(seat) = room.seats.get(guest.seat) else {
          continue;
        };
        let seed = hash_ints(&[
          i32::try_from(*landmark).unwrap_or(0),
          i32::try_from(*standing).unwrap_or(0),
          i32::try_from(number).unwrap_or(0),
        ]);
        let id = GUEST_NUMBERS + u64::from(seed);
        let look = dress(seed, id, guest.girth);
        let pose = gaits.pose(id, moment.dt, 0.0, Stance::Sitting, 0.0);

        living.push(Living {
          kind: LifeKind::Person,
          variant: look.variant,
          at: [
            seat.at[0],
            seat.at[1] + seated_at(SEAT_HEIGHT, look.height),
            seat.at[2],
          ],
          turn: [seat.turn, 0.0, 0.0],
          size: look.size(),
          pose: LivingPose::Figure(pose),
          dyes: look.dyes,
          pieces: look.pieces,
        });
      }
    }
  }
}

/// One inn's tap room, from its plan: every seat in the room, each facing the table
/// nearest it, and the guests the rule draws for them.
fn tap_room_of(land: &Arc<Land>, key: (usize, usize)) -> TapRoom {
  let (landmark, standing) = key;
  let empty = TapRoom {
    seats: Vec::new(),
    guests: Vec::new(),
  };
  let Some(site) = land.site_built(landmark) else {
    return empty;
  };
  let Some(stood) = site.standings.get(standing) else {
    return empty;
  };
  let Subject::Building { plan, .. } = &stood.subject else {
    return empty;
  };

  if plan.kind != BuildingKind::Inn {
    return empty;
  }

  let Some(room) = plan
    .rooms
    .iter()
    .find(|room| room.storey == 0 && room.purpose == RoomUse::TapRoom)
  else {
    return empty;
  };
  let inside =
    |x: f64, z: f64| (room.west..=room.east).contains(&x) && (room.north..=room.south).contains(&z);
  // The plan's floor is measured from the building's own origin, which stands on the
  // ground: a seat's height on the map is both together.
  let floor = stood.y + plan.floor_level(0);
  let tables: Vec<(f64, f64)> = plan
    .furniture
    .iter()
    .filter(|placed| placed.storey == 0 && is_table(placed.piece) && inside(placed.x, placed.z))
    .map(|placed| (placed.x, placed.z))
    .collect();
  let mut seats = Vec::new();

  for placed in &plan.furniture {
    if placed.storey != 0 || !is_seat(placed.piece) || !inside(placed.x, placed.z) {
      continue;
    }

    // A sitter faces the middle of the table nearest their seat, and only a seat with a
    // table by it is a place to sit at all: a stool by a cask is not.
    let nearest = tables
      .iter()
      .map(|&(x, z)| ((x - placed.x).hypot(z - placed.z), x, z))
      .filter(|&(away, _, _)| away <= AT_A_TABLE)
      .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, x, z)) = nearest else {
      continue;
    };
    // The plan's own frame turned onto the map, as the seat's place is.
    let turn = (x - placed.x).atan2(z - placed.z) + stood.turn;
    let (east, south) = on_map(stood, placed.x, placed.z);

    seats.push(Seat {
      at: [east, floor, south],
      turn,
    });
  }

  let guests = patrons(seats.len(), seed_of(landmark, standing));

  TapRoom { seats, guests }
}

/// The number an inn's guests are drawn by: its landmark and its place among the
/// landmark's things, so that the same inn keeps the same guests every run.
fn seed_of(landmark: usize, standing: usize) -> u32 {
  hash_ints(&[
    i32::try_from(landmark).unwrap_or(0),
    i32::try_from(standing).unwrap_or(0),
  ])
}
