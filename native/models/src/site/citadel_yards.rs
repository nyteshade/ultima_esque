//! What stands in a citadel's court and its outer ward.

use std::f64::consts::FRAC_PI_2;

use rules::interiors::climate::Climate;

use crate::yard::YardItem;

use super::boundary::HEDGE;
use super::citadel::{CitadelPlan, STONE, WAY};
use super::facing::Facing;
use super::lot::Lot;
use super::patch::Patch;
use super::planting::garden_tree;
use super::site_builder::{OFF_STREET, SiteBuilder};

/// Colours of the two stalls by the gate: the citadel's livery and a blue. Same
/// values as `roof` and the second stall's awning in
/// `renderer/interiors/rooms/citadel-yard.js`.
const AWNINGS: [[u8; 3]; 2] = [[0x6a, 0x2f, 0x3f], [0x3f, 0x6f, 0x8a]];

/// Size of each of the court's two gardens, in metres across and along the way: a
/// parterre of four beds' width, as long as the court allows.
const GARDEN: (f64, f64) = (9.0, 16.0);

/// How far a garden stands from the paved way and from the throne hall's front, in
/// metres: a walk beside the way, and the ground before the hall's doors.
const GARDEN_OFF: (f64, f64) = (2.0, 4.0);

/// Width of the gap in a garden's hedge, in metres: two walking abreast.
const GARDEN_GAP: f64 = 2.4;

/// Side of the paved square round the court's fountain, in metres: the fountain's
/// 5.6 m basin and a walk of 4 m round it.
const FOUNTAIN_SQUARE: f64 = 14.0;

/// How far apart the things of a yard in the outer ward stand, in metres: room to lead
/// a horse or swing a pole between them.
const YARD_PITCH: f64 = 6.0;

/// How far a yard's things stand from the curtain they are ranged along, in metres.
const YARD_OFF: f64 = 5.0;

/// Size of one bed of the kitchen garden, in metres, and the path between two beds.
const BED: (f64, f64, f64) = (7.0, 5.0, 1.5);

impl SiteBuilder {
  /// One of the court's gardens on a lot whose front is the walk beside the way: a
  /// hedge all round with a gap in its front, a statue in the middle, a seat each side
  /// of it and a tree in each back corner.
  fn court_garden(&mut self, lot: &Lot) {
    let edge = HEDGE / 2.0;
    let middle = lot.width / 2.0;

    self.hedge_along(lot, true, edge, 0.0, middle - GARDEN_GAP / 2.0);
    self.hedge_along(lot, true, edge, middle + GARDEN_GAP / 2.0, lot.width);
    self.hedge_along(lot, true, lot.depth - edge, 0.0, lot.width);
    self.hedge_back(lot, true, edge, HEDGE, lot.depth - HEDGE);
    self.hedge_back(lot, true, lot.width - edge, HEDGE, lot.depth - HEDGE);

    let (x, z) = lot.at(middle, lot.depth / 2.0);

    self.yard(YardItem::Statue, x, z, lot.turn());

    for side in [-1.0, 1.0] {
      let (x, z) = lot.at(middle + side * lot.width / 4.0, lot.depth / 2.0);

      self.yard(
        YardItem::Seat { backed: true },
        x,
        z,
        lot.turn() - side * FRAC_PI_2,
      );

      let (x, z) = lot.at(
        middle + side * (middle - HEDGE * 2.0),
        lot.depth - HEDGE * 2.0,
      );

      self.tree(garden_tree(Climate::Temperate), x, z);
    }
  }

  /// The court before the throne hall, whose front is at `hall_front` metres south of
  /// the citadel's middle: a fountain on the paved way in a paved square, a hedged
  /// garden each side of the way, and lamps along it.
  pub(super) fn citadel_court(&mut self, plan: &CitadelPlan, hall_front: f64) {
    let gate_in = plan.inner.south - plan.inner_gate;
    let middle = f64::midpoint(hall_front, gate_in);

    self.pave(
      &Patch::about(0.0, middle, FOUNTAIN_SQUARE / 2.0, FOUNTAIN_SQUARE / 2.0),
      STONE.1,
    );
    self.yard(YardItem::Fountain, 0.0, middle, 0.0);

    for side in [-1.0, 1.0] {
      let near = FOUNTAIN_SQUARE / 2.0 + GARDEN_OFF.0;
      let garden = Patch::between(
        (side * near, hall_front + GARDEN_OFF.1),
        (
          side * (near + GARDEN.0),
          hall_front + GARDEN_OFF.1 + GARDEN.1,
        ),
      );
      let facing = if side < 0.0 {
        Facing::East
      } else {
        Facing::West
      };

      self.court_garden(&Lot::of_patch(&garden, facing));

      for z in [hall_front + GARDEN_OFF.0, gate_in - GARDEN_OFF.0] {
        self.yard(YardItem::Lamp, side * (WAY / 2.0 + OFF_STREET), z, 0.0);
      }

      // The citadel's banners fly each side of the throne hall's door.
      self.yard(
        YardItem::Flagpole { banner: AWNINGS[0] },
        side * (WAY + OFF_STREET),
        hall_front + GARDEN_OFF.0,
        0.0,
      );
    }
  }

  /// What stands in the outer ward: a practice yard with a quintain, pells and butts
  /// beyond the smithy, a rick, a cart, firewood and a dung heap beyond the storehouse, a kitchen garden and
  /// fruit trees against the north curtain, a well in each half, and stalls, a cart
  /// and lamps inside the gate.
  pub(super) fn citadel_wards(&mut self, plan: &CitadelPlan) {
    let (garrison, household) = (-plan.flip, plan.flip);
    let range_x = plan.outer.east - YARD_OFF;
    let south = plan.outer.south - YARD_OFF;

    for step in 0..4_u8 {
      let z = south - f64::from(step) * YARD_PITCH;
      // The garrison's side: a quintain to tilt at, pells to strike, butts to shoot at.
      let practice = match step {
        0 => YardItem::ArcheryButt,
        1 | 2 => YardItem::Pell,
        _ => YardItem::Quintain,
      };

      self.yard(practice, garrison * range_x, z, Facing::North.turn());

      let turn = self.wander(1.0);
      let stores = match step {
        0 => YardItem::HayRick,
        1 => YardItem::DungHeap,
        2 => YardItem::Woodpile,
        _ => YardItem::Cart,
      };

      self.yard(stores, household * (range_x - YARD_OFF), z, turn);
    }

    self.yard(YardItem::StoneShot, garrison * (WAY + YARD_OFF), south, 0.0);
    self.yard(YardItem::Barrels, household * (WAY + YARD_OFF), south, 0.0);

    // The kitchen garden: beds in a row against the north curtain, on the side the
    // barn is not, with fruit trees between them and the inner ward.
    for bed in 0..3_u8 {
      let x = household * (YARD_PITCH + BED.0 / 2.0 + f64::from(bed) * (BED.0 + BED.2));

      self.yard(
        YardItem::Plot {
          width: BED.0,
          depth: BED.1,
        },
        x,
        plan.outer.north + BED.2 + BED.1 / 2.0,
        0.0,
      );
      self.tree(
        garden_tree(Climate::Temperate),
        x,
        plan.ring.north - YARD_OFF,
      );
    }

    for side in [-1.0, 1.0] {
      let between = f64::midpoint(plan.ring.east, plan.outer.east);

      self.yard(
        YardItem::Well,
        side * between,
        plan.ring.north - YARD_OFF,
        0.0,
      );

      let gate_in = plan.outer.south - plan.outer_gate;
      let by_way = side * (WAY / 2.0 + OFF_STREET);

      self.yard(YardItem::Cresset, by_way, gate_in - YARD_OFF, 0.0);
      self.yard(
        YardItem::Lamp,
        by_way,
        plan.ring.south + YARD_OFF + YARD_PITCH,
        0.0,
      );

      let awning = if side < 0.0 { AWNINGS[0] } else { AWNINGS[1] };

      self.yard(
        YardItem::Stall { awning },
        side * (WAY + YARD_OFF),
        f64::midpoint(gate_in, plan.ring.south) + YARD_OFF,
        -side * FRAC_PI_2,
      );
    }
  }
}
