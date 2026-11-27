//! A keep: a small castle, its tower and hall in a walled bailey.
//!
//! The bailey is filled as a working castle's was: the lord's range across the far
//! side from the gate (the keep's tower, the great hall, and the storehouse that
//! serves the hall's kitchen), the garrison's barracks, the smithy and the mews against
//! one side curtain, the chapel and the stables against the other, a well in the middle,
//! and by
//! the gate a yard to practise arms in and a yard for carts and fodder.

use crate::building::{BuildingKind, BuildingStyle, DOOR_APPROACH};
use crate::yard::YardItem;

use super::defences::{Defences, OFF_CURTAIN};
use super::facing::Facing;
use super::lot::Lot;
use super::patch::Patch;
use super::site::Site;
use super::site_builder::{OFF_STREET, SiteBuilder, WAY_BETWEEN};
use super::site_kind::SiteKind;
use super::tread::Worn;

/// Size of a keep's bailey over its wall, in metres. Same values as `w` and `d` of
/// `renderer/interiors/rooms/keep-yard.js`: 66 by 58, seven tiles by six. A small
/// castle's ward: Goodrich's is about 50 m square, Bodiam's 46 by 50.
const SIZE: (f64, f64) = (66.0, 58.0);

/// Height and thickness of the curtain wall, in metres. Same height as the bailey's `h`
/// in keep-yard.js; a curtain wall of that height is about 2 m thick.
const WALL: (f64, f64) = (8.0, 2.0);

/// Colour of the wall's stone and the paving. Same values as in keep-yard.js and the
/// default paving of `renderer/interiors/yard/paving.js`.
const STONE: ([u8; 3], [u8; 3]) = ([0xa9, 0xa5, 0x9b], [0xa8, 0x9a, 0x78]);

/// Colour of the banner flown before the hall: the slate blue of the keep's roofs.
const BANNER: [u8; 3] = [0x4f, 0x5d, 0x7a];

/// Colour of the bailey's cobbles: river stones, darker and greyer than the way's
/// flags.
const COBBLES: [u8; 3] = [0x8d, 0x86, 0x78];

/// Width of the paved way from the gate to the hall door, in metres: a cart's.
const WAY: f64 = 5.0;

/// How far a side range's first building stands from the lord's range, in metres:
/// the ground kept before the doors of the tower and the storehouse (2.5 m) and half a
/// metre.
const BELOW_LORDS_RANGE: f64 = 3.0;

/// The gap between two buildings of a side range, in metres: a hand cart's way
/// through to the curtain behind, and what lets three buildings stand between the
/// lord's range and the gate's side of a bailey this size.
const RANGE_GAP: f64 = 2.3;

/// How far from the bailey's middle line the well stands, and how far north of the
/// bailey's middle, in metres: beside the way, before the barracks.
const WELL_AT: (f64, f64) = (7.0, 0.0);

/// How far along its wall from a door's middle a thing set beside the door stands, in
/// metres: clear of the 4 m of ground kept before the door.
const BESIDE_DOOR: f64 = 3.2;

/// Where the things of the two yards by the gate stand, in metres from the bailey's
/// middle line (x, outward) and from the curtain's inner face on the gate's side (z,
/// inward): the pells men strike at, the butts they shoot at, and on the other side
/// the hay, the cart and the firewood.
const YARD_SPOTS: [(f64, f64); 4] = [(12.0, 5.0), (17.0, 8.0), (22.0, 4.0), (26.0, 9.0)];

impl SiteBuilder {
  /// What stands about a keep's bailey: the well with its trough beside the way, a
  /// horse trough and a rail before the stables, the lord's banner and a cresset each
  /// side of the hall's door and of the gate, a heap of stone shot, and by the gate
  /// the practice yard on the garrison's side (a quintain, pells and butts) and the
  /// cart yard on the stables' (a rick, a cart, firewood, a dung heap).
  fn keep_yards(&mut self, inside: &Patch, flip: f64, hall_door: f64, gate_in: f64) {
    self.yard(YardItem::Well, -flip * WELL_AT.0, WELL_AT.1, 0.0);
    self.yard(
      YardItem::Trough,
      -flip * (WELL_AT.0 + WAY / 2.0),
      WELL_AT.1,
      Facing::East.turn(),
    );
    self.yard(
      YardItem::HorseTrough,
      flip * WELL_AT.0,
      WELL_AT.1 + WAY,
      Facing::East.turn(),
    );
    self.yard(
      YardItem::HitchingRail,
      flip * WELL_AT.0,
      WELL_AT.1 + WAY * 2.0,
      Facing::East.turn(),
    );
    self.yard(
      YardItem::Flagpole { banner: BANNER },
      flip * (WAY + OFF_STREET),
      hall_door + WAY_BETWEEN,
      0.0,
    );
    self.yard(
      YardItem::StoneShot,
      -flip * (WAY + OFF_STREET),
      gate_in - WAY,
      0.0,
    );

    for side in [-1.0, 1.0] {
      for z in [gate_in - WAY, hall_door + WAY_BETWEEN] {
        self.yard(YardItem::Cresset, side * (WAY / 2.0 + OFF_STREET), z, 0.0);
      }
    }

    // By the smithy's door a grindstone; by the stable's a hay rack; a dovecote and
    // a sawhorse with the day's wood in the middle of the garrison's side.
    if let Some((x, z)) = self.doorstep_of(BuildingKind::Smithy) {
      self.yard(
        YardItem::Grindstone,
        x,
        z + BESIDE_DOOR,
        Facing::East.turn(),
      );
    }

    if let Some((x, z)) = self.doorstep_of(BuildingKind::Stable) {
      self.yard(YardItem::HayRack, x, z + BESIDE_DOOR, Facing::East.turn());
    }

    self.yard(
      YardItem::Dovecote,
      -flip * WELL_AT.0,
      WELL_AT.1 + WAY * 2.0,
      0.0,
    );
    self.yard(
      YardItem::Sawhorse,
      -flip * (WELL_AT.0 + WAY),
      WELL_AT.1 + WAY * 2.0,
      0.0,
    );

    for (at, &(out, back)) in YARD_SPOTS.iter().enumerate() {
      let z = inside.south - back;
      let turn = self.wander(1.0);
      // The garrison's side: men tilt at the quintain, strike at the pells and shoot
      // at the butts, which face up the yard.
      let practice = match at {
        0 => YardItem::Quintain,
        1 | 2 => YardItem::Pell,
        _ => YardItem::ArcheryButt,
      };

      self.yard(practice, -flip * out, z, Facing::North.turn());

      let stores = match at {
        0 => YardItem::Cart,
        1 => YardItem::HayRick,
        2 => YardItem::Woodpile,
        _ => YardItem::DungHeap,
      };

      self.yard(stores, flip * out, z, turn);
    }
  }
}

impl Site {
  /// A keep, varied by `seed` in which side its barracks and its chapel stand and in
  /// its furnishing: the keep's tower, the great hall and a storehouse across the
  /// north of the bailey, barracks and a smithy against one side curtain, a chapel and
  /// stables against the other, a paved way from the gatehouse to the hall, a well,
  /// lamps, a practice yard with pells and butts and a yard with hay and a cart by the
  /// gate, inside a curtain wall with a tower on each corner and each side of the
  /// gate.
  #[must_use]
  pub fn keep(seed: u32) -> Self {
    let mut builder = SiteBuilder::new(SiteKind::Keep, SIZE.0, SIZE.1, seed);
    let castle = BuildingStyle::CASTLE;
    let defences = Defences {
      half_width: SIZE.0 / 2.0,
      half_depth: SIZE.1 / 2.0,
      height: WALL.0,
      thickness: WALL.1,
      stone: STONE.0,
      style: castle,
    };
    let inside = defences.inside();
    let ground = inside.grown(-OFF_CURTAIN);
    let gate_reach = builder.defences(&defences);
    let flip = if builder.chance(0.5) { -1.0 } else { 1.0 };
    let lords = [
      (BuildingKind::KeepTower, castle),
      (BuildingKind::GreatHall, castle),
      (BuildingKind::Storehouse, castle),
    ];
    // Nearest the gate first: the mews and kennel, the smithy, the barracks.
    let garrison = [
      (BuildingKind::Shed, BuildingStyle::BOARDED),
      (BuildingKind::Smithy, castle),
      (BuildingKind::Barracks, castle),
    ];
    // Nearest the gate first: the stables, then the chapel. (A kitchen beside them
    // does not fit: the three would need 33.6 m of the 31 m between the lord's range
    // and the gate's side.)
    let household = [
      (BuildingKind::Stable, BuildingStyle::BOARDED),
      (BuildingKind::Chapel, castle),
    ];
    // The lord's range fills the north side, the hall in the middle of it.
    let spare = ground.width() - builder.range_length(&lords);
    let north = Lot::of_patch(&ground, Facing::South);
    let mut lords_in_order = lords;

    if flip < 0.0 {
      lords_in_order.reverse();
    }

    builder.range(&north, &lords_in_order, 0.0, spare / 2.0);

    // The hall's door is where the way from the gate ends; the side ranges run from
    // below the lord's range toward the gate.
    let (hall_half, _) = builder.half_size(BuildingKind::GreatHall, &castle);
    let door = builder
      .doorstep_of(BuildingKind::GreatHall)
      .unwrap_or((0.0, ground.north));
    let hall_front = door.1 - DOOR_APPROACH;
    let below = hall_front + BELOW_LORDS_RANGE;
    let hall_door = hall_front + OFF_STREET;

    for (side, kinds) in [(-flip, garrison.to_vec()), (flip, household.to_vec())] {
      let facing = if side < 0.0 {
        Facing::East
      } else {
        Facing::West
      };
      let strip = Patch::between(
        (side * hall_half, below),
        (side * ground.east, ground.south),
      );
      let lot = Lot::of_patch(&strip, facing);
      let length = builder.range_length(&kinds) + RANGE_GAP * crate::number::real(kinds.len() - 1);
      let mut in_order = kinds.to_vec();

      // A lot that faces east runs north along its front, one that faces west south:
      // either way the first of `kinds` is to stand nearest the gate.
      if facing == Facing::West {
        in_order.reverse();
      }

      let from = if facing == Facing::West {
        0.0
      } else {
        lot.width - length
      };

      builder.range(&lot, &in_order, from, RANGE_GAP);
    }

    builder.wall_stairs(&defences, &[Facing::South]);
    // A bailey is cobbled from wall to wall: grass has no chance in it, and earth
    // would be mud by November.
    builder.tread(&inside, Worn::Laid(COBBLES));
    builder.pave(
      &Patch::between((-WAY / 2.0, hall_door), (WAY / 2.0, SIZE.1 / 2.0)),
      STONE.1,
    );
    // Where the hall's door is not on the gate's line the way turns along the hall's
    // front to reach it.
    builder.pave(
      &Patch::between(
        (door.0.min(-WAY / 2.0), hall_door),
        (door.0.max(WAY / 2.0), hall_door + WAY),
      ),
      STONE.1,
    );
    builder.keep_yards(&inside, flip, hall_door, inside.south - gate_reach);
    builder.finish()
  }
}
