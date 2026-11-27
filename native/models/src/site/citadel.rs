//! A citadel: a throne hall in an inner ward, inside an outer ward.
//!
//! The plan is a concentric castle's (Beaumaris, Caerphilly): an inner ward with its
//! own higher wall and gatehouse stands in the middle of the outer one, the two gates
//! in line. The throne hall fills the far side of the inner ward on that line, with
//! the court before it; the outer ward round it holds what serves the place.

use crate::building::{BuildingKind, BuildingStyle, DOOR_APPROACH};

use super::defences::{Defences, OFF_CURTAIN, TOWER_SPACING_MOST};
use super::facing::Facing;
use super::lot::Lot;
use super::patch::Patch;
use super::site::Site;
use super::site_builder::{OFF_STREET, SiteBuilder};
use super::site_kind::SiteKind;
use super::tread::Worn;

/// Size of a citadel over its outer wall, in metres. Same values as `w` and `d` of
/// `renderer/interiors/rooms/citadel-yard.js`: 130 by 110, thirteen tiles by eleven.
/// Beaumaris is about 130 m across its outer ward.
const SIZE: (f64, f64) = (130.0, 110.0);

/// Height and thickness of the outer curtain wall, in metres. Same height as the
/// court's `h` in citadel-yard.js; walls of 10 m are about 2.4 m thick.
const WALL: (f64, f64) = (10.0, 2.4);

/// Size of the inner ward over its wall, in metres: as wide and as deep as two towers
/// may stand apart, so its sides need none between their corners; that is deep
/// enough for a throne hall of 38 m and a court of 19 m before its door.
const INNER: (f64, f64) = (TOWER_SPACING_MOST, TOWER_SPACING_MOST);

/// How much higher the inner ward's wall stands than the outer, in metres: a storey,
/// so that men on the inner wall shoot over the heads of those on the outer, which is
/// the whole point of building one ward inside another.
const INNER_HIGHER: f64 = 3.0;

/// Colour of the pale stone and of the paving. Same values as `pale` and the paving in
/// citadel-yard.js.
pub(super) const STONE: ([u8; 3], [u8; 3]) = ([0xc3, 0xbd, 0xb0], [0xc9, 0xc1, 0xab]);

/// Width of the paved way from the outer gate through the inner gate to the throne
/// hall's door, in metres: a procession four abreast with a guard each side.
pub(super) const WAY: f64 = 8.0;

/// Colour of the inner court's gravel: the pale stone, crushed.
const GRAVEL: [u8; 3] = [0xb4, 0xab, 0x96];

/// Colour of the cobbles of the way round the inner ward: river stones.
const COBBLES: [u8; 3] = [0x8d, 0x86, 0x78];

/// Width of the worn way round the inner ward's wall, in metres: a cart and the men
/// who walk beside it.
const ROUND_WAY: f64 = 7.5;

/// The gap between two buildings of one range, in metres: a way a cart backs into.
const RANGE_GAP: f64 = 4.0;

/// The gap between two buildings of the inner ward, in metres: the ground kept before
/// a door in a side wall, less the half wall it is measured from.
const COURT_GAP: f64 = 2.4;

/// The least room between the throne hall's side and a side curtain for the
/// household's buildings to stand beside the hall, in metres: the great hall's 14 m,
/// the ground kept behind its back door and a way before its front.
const BESIDE_THRONE: f64 = 17.5;

/// How far the ranges of the outer ward's sides keep from the ward's middle line, in
/// metres: clear of the tower that stands halfway along each side curtain, whose foot
/// and door are there.
const CLEAR_OF_MID_TOWER: f64 = 7.0;

/// What a citadel is laid out from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct CitadelPlan {
  /// The ground of the outer ward that may be built on: inside its curtain.
  pub(super) outer: Patch,
  /// The ground the inner ward covers, over its wall.
  pub(super) ring: Patch,
  /// The ground of the inner ward that may be built on.
  pub(super) inner: Patch,
  /// How far inside the outer curtain's inner face its gatehouse reaches, in metres.
  pub(super) outer_gate: f64,
  /// How far inside the inner curtain's inner face its gatehouse reaches.
  pub(super) inner_gate: f64,
  /// 1 or -1: which side of the middle line the garrison's side of each ward is.
  pub(super) flip: f64,
}

impl SiteBuilder {
  /// The buildings of a citadel's two wards. In the inner ward: the throne hall across
  /// the north, a great hall for the household against one side curtain, the chapel
  /// and the treasury tower against the other. In the outer ward: barracks and a
  /// smithy along one side, stables and a storehouse along the other, a barn against
  /// the north curtain and lodgings each side of the gate.
  fn citadel_buildings(&mut self, plan: &CitadelPlan) {
    let style = BuildingStyle::CITADEL;
    let boarded = BuildingStyle::BOARDED;
    let throne = [(BuildingKind::ThroneHall, style)];
    let spare = plan.inner.width() - self.range_length(&throne);

    self.range(
      &Lot::of_patch(&plan.inner, Facing::South),
      &throne,
      spare / 2.0,
      0.0,
    );

    let (throne_half, throne_depth) = self.half_size(BuildingKind::ThroneHall, &style);
    // The household's buildings stand against the side curtains: beside the throne
    // hall where it leaves room each side, and otherwise below its front.
    let beside = plan.inner.east - throne_half - COURT_GAP >= BESIDE_THRONE;
    let (near, from_z) = if beside {
      (throne_half + COURT_GAP, plan.inner.north)
    } else {
      (0.0, plan.inner.north + throne_depth * 2.0 + COURT_GAP)
    };
    let side_of = |side: f64| {
      if side < 0.0 {
        Facing::East
      } else {
        Facing::West
      }
    };

    for (side, kinds) in [
      (-plan.flip, vec![(BuildingKind::GreatHall, style)]),
      (
        plan.flip,
        vec![
          (BuildingKind::Chapel, style),
          (BuildingKind::KeepTower, style),
        ],
      ),
    ] {
      let strip = Patch::between(
        (side * near, from_z),
        (side * plan.inner.east, plan.inner.south),
      );
      let lot = Lot::of_patch(&strip, side_of(side));
      let length = self.range_length(&kinds) + COURT_GAP * crate::number::real(kinds.len() - 1);
      // Packed toward the north, whichever way the lot's front runs.
      let from = if lot.facing == Facing::West {
        0.0
      } else {
        (lot.width - length).max(0.0)
      };

      self.range(&lot, &kinds, from, COURT_GAP);
    }

    // The outer ward's sides: two ranges each, north and south of the mid tower.
    for (side, north, south) in [
      (
        -plan.flip,
        vec![
          (BuildingKind::Barracks, style),
          (BuildingKind::Barracks, style),
        ],
        vec![(BuildingKind::Smithy, style)],
      ),
      (
        plan.flip,
        vec![
          (BuildingKind::Stable, boarded),
          (BuildingKind::Stable, boarded),
        ],
        vec![(BuildingKind::Storehouse, style)],
      ),
    ] {
      for (kinds, from_z, to_z) in [
        (north, plan.outer.north, -CLEAR_OF_MID_TOWER),
        (south, CLEAR_OF_MID_TOWER, plan.outer.south),
      ] {
        let strip = Patch::between(
          (side * (plan.ring.east + OFF_STREET), from_z),
          (side * plan.outer.east, to_z),
        );
        let lot = Lot::of_patch(&strip, side_of(side));
        let length = self.range_length(&kinds) + RANGE_GAP;
        // Each range begins beside the mid tower and runs away from it.
        let toward_south = to_z > 0.0;
        let from = if (lot.facing == Facing::West) == toward_south {
          0.0
        } else {
          (lot.width - length).max(0.0)
        };

        self.range(&lot, &kinds, from, RANGE_GAP);
      }
    }

    // Against the north curtain, clear of its mid tower: a barn one side.
    let barn = Patch::between(
      (-plan.flip * CLEAR_OF_MID_TOWER, plan.outer.north),
      (-plan.flip * plan.ring.east, plan.ring.north - RANGE_GAP),
    );

    self.range(
      &Lot::of_patch(&barn, Facing::South),
      &[(BuildingKind::Barn, boarded)],
      RANGE_GAP,
      0.0,
    );

    // Each side of the outer gate: lodgings against the south curtain.
    for side in [-1.0, 1.0] {
      let strip = Patch::between(
        (side * (WAY * 1.5), plan.ring.south + RANGE_GAP),
        (side * plan.ring.east, plan.outer.south),
      );
      let lot = Lot::of_patch(&strip, Facing::North);

      self.range(
        &lot,
        &[
          (BuildingKind::TownHouse, style),
          (BuildingKind::TownHouse, style),
        ],
        0.0,
        COURT_GAP,
      );
    }
  }
}

impl Site {
  /// A citadel, varied by `seed` in which side its garrison keeps and in its
  /// furnishing: an inner ward with its own wall, towers and gatehouse inside the
  /// outer one, the two gates in line with the throne hall's door; in the inner ward
  /// the throne hall, a great hall, a chapel and a treasury tower round a paved court
  /// with a fountain and hedged gardens; in the outer ward barracks, stables, a
  /// smithy, a storehouse, a barn, lodgings by the gate, a practice yard, kitchen
  /// gardens and wells.
  #[must_use]
  pub fn citadel(seed: u32) -> Self {
    let mut builder = SiteBuilder::new(SiteKind::Citadel, SIZE.0, SIZE.1, seed);
    let style = BuildingStyle::CITADEL;
    let outer = Defences {
      half_width: SIZE.0 / 2.0,
      half_depth: SIZE.1 / 2.0,
      height: WALL.0,
      thickness: WALL.1,
      stone: STONE.0,
      style,
    };
    let inner = Defences {
      half_width: INNER.0 / 2.0,
      half_depth: INNER.1 / 2.0,
      height: WALL.0 + INNER_HIGHER,
      ..outer
    };
    let outer_gate = builder.defences(&outer);
    let inner_gate = builder.defences(&inner);
    let flip = if builder.chance(0.5) { -1.0 } else { 1.0 };
    let plan = CitadelPlan {
      outer: outer.inside().grown(-OFF_CURTAIN),
      ring: Patch::about(0.0, 0.0, inner.half_width, inner.half_depth),
      inner: inner.inside().grown(-OFF_CURTAIN),
      outer_gate,
      inner_gate,
      flip,
    };
    builder.citadel_buildings(&plan);

    // The way runs from the outer gate through the inner gate to the throne hall's
    // door.
    let door = builder
      .doorstep_of(BuildingKind::ThroneHall)
      .unwrap_or((0.0, plan.inner.north));
    let hall_front = door.1 - DOOR_APPROACH;

    // The inner ward's court is gravelled from wall to wall; in the outer ward the
    // way round the inner ward's wall is cobbled.
    builder.tread(&inner.inside(), Worn::Laid(GRAVEL));

    for strip in [
      Patch {
        south: plan.ring.north,
        north: plan.ring.north - ROUND_WAY,
        ..plan.outer
      },
      Patch {
        north: plan.ring.south,
        south: plan.ring.south + ROUND_WAY,
        ..plan.outer
      },
      Patch {
        east: plan.ring.west,
        west: plan.ring.west - ROUND_WAY,
        ..plan.outer
      },
      Patch {
        west: plan.ring.east,
        east: plan.ring.east + ROUND_WAY,
        ..plan.outer
      },
    ] {
      builder.tread(&strip, Worn::Laid(COBBLES));
    }

    builder.pave(
      &Patch::between(
        (-WAY / 2.0, hall_front + OFF_STREET),
        (WAY / 2.0, SIZE.1 / 2.0),
      ),
      STONE.1,
    );
    builder.wall_stairs(
      &outer,
      &[Facing::South, Facing::East, Facing::West, Facing::North],
    );
    builder.wall_stairs(&inner, &[Facing::South]);
    builder.citadel_court(&plan, hall_front);
    builder.citadel_wards(&plan);
    builder.finish()
  }
}
