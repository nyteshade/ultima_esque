//! A settlement's defences: its curtain wall, its gatehouse and its towers.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::building::{BuildingKind, BuildingStyle};
use crate::number::{real, whole};

use crate::yard::YardItem;

use super::curtain_wall::CurtainWall;
use super::facing::Facing;
use super::patch::Patch;
use super::site::SiteThing;
use super::site_builder::SiteBuilder;

/// Where the gate is along the front of a gatehouse, in metres from its middle. Same
/// value as `GATE_X` of the gatehouse's plan: the gatehouse is moved the other way so
/// the gate is on the settlement's middle line.
const GATE_OFFSET: f64 = 1.0;

/// The most two towers on one wall stand apart, middle to middle, in metres. A tower
/// is there to shoot along the foot of the curtain beside it, so no part of a wall may
/// be further from a tower than a bow is sure at: half this, 35 m, the range a
/// crossbow or a war bow still hits a man at every time. Built walls agree: Conwy's
/// towers stand about 46 m apart, Carcassonne's inner wall's about 46, Caernarfon's
/// town wall's about 64.
pub(super) const TOWER_SPACING_MOST: f64 = 70.0;

/// How far a castle's buildings stand off the inside of its curtain, in metres: a
/// drain for the eavesdrip and a way a mason can get along. It is what keeps the
/// corner of a building that stands in a corner of the ward off the ground before
/// the corner tower's door: that ground ends 5.2 m from the tower's middle along the
/// diagonal, the tower's middle is the wall's outside corner, and the thinnest
/// curtain here is 2 m thick, so (2.0 + 1.7) x 1.414 = 5.23 m.
pub(super) const OFF_CURTAIN: f64 = 1.7;

/// How far a tower beside a gate is let into the gatehouse's side, in metres: the
/// thickness of the gatehouse's own wall, so the two read as one work.
const FLANK_BITE: f64 = 0.6;

/// Width of a stair up to a wall-walk between the wall and its own parapet, in metres:
/// one man going up with a sheaf of arrows. The stairs built against castle curtains
/// are 0.9 to 1.2 m wide.
const STAIR_WIDTH: f64 = 1.1;

/// How much deeper a wall stair stands out from its wall than its own width, in
/// metres. Same value as the parapet's thickness in `yard/wall_stair.rs`.
const STAIR_PARAPET: f64 = 0.3;

/// The gap left between a wall stair and the wall it climbs, in metres: a mortar
/// joint, so the two are not taken to stand in each other.
const STAIR_JOINT: f64 = 0.01;

/// What a ring of defences is built like.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Defences {
  /// Half the ring's size along x, over the wall's outside faces, in metres.
  pub(super) half_width: f64,
  /// Half its size along z.
  pub(super) half_depth: f64,
  /// Height of the wall to its walk, in metres.
  pub(super) height: f64,
  /// Thickness of the wall, in metres.
  pub(super) thickness: f64,
  /// Colour of the wall's stone.
  pub(super) stone: [u8; 3],
  /// How its gatehouse and towers are built.
  pub(super) style: BuildingStyle,
}

impl Defences {
  /// The ground inside the wall's inner faces.
  pub(super) fn inside(&self) -> Patch {
    Patch::about(
      0.0,
      0.0,
      self.half_width - self.thickness,
      self.half_depth - self.thickness,
    )
  }
}

impl SiteBuilder {
  /// Half the size of a building of `kind` along x and z, as its plan draws it.
  pub(super) fn half_size(&mut self, kind: BuildingKind, style: &BuildingStyle) -> (f64, f64) {
    match self.plan(kind, style) {
      SiteThing::Building(plan) => plan.footprint.half_extent(),
      _ => (0.0, 0.0),
    }
  }

  /// Stands a wall tower with its middle at (`x`, `z`), its door turned by `turn`.
  fn tower(&mut self, defences: &Defences, x: f64, z: f64, turn: f64) {
    let tower = self.plan(BuildingKind::WallTower, &defences.style);

    self.fixed(tower, x, z, turn);
  }

  /// Stands towers along one straight run of wall between two places where towers
  /// already stand, as few as leave no two more than [`TOWER_SPACING_MOST`] apart, each
  /// with its door turned by `turn`.
  fn interval_towers(&mut self, defences: &Defences, from: (f64, f64), to: (f64, f64), turn: f64) {
    let length = (to.0 - from.0).hypot(to.1 - from.1);
    let stretches = whole((length / TOWER_SPACING_MOST).ceil()).max(1);

    for at in 1..stretches {
      let share = real(at) / real(stretches);

      self.tower(
        defences,
        from.0 + (to.0 - from.0) * share,
        from.1 + (to.1 - from.1) * share,
        turn,
      );
    }
  }

  /// Walls a rectangle of ground about the settlement's middle: the curtain wall with
  /// a gap in its south side, the gatehouse in the gap with its gate on the middle
  /// line and standing out as far as the towers do, a round tower let into each side
  /// of the gatehouse, one on each corner with its door toward the middle, and towers
  /// between wherever two would otherwise stand more than [`TOWER_SPACING_MOST`] apart.
  /// Returns how far inside the wall's inner face the gatehouse reaches, in metres.
  pub(super) fn defences(&mut self, defences: &Defences) -> f64 {
    let (half_width, half_depth) = (defences.half_width, defences.half_depth);
    let (gate_half_width, gate_half_depth) =
      self.half_size(BuildingKind::Gatehouse, &defences.style);
    let (radius, _) = self.half_size(BuildingKind::WallTower, &defences.style);
    let flank = gate_half_width + radius - FLANK_BITE;

    self.wall(CurtainWall {
      half_width,
      half_depth,
      height: defences.height,
      thickness: defences.thickness,
      gap: (
        -GATE_OFFSET - gate_half_width + defences.thickness / 4.0,
        -GATE_OFFSET + gate_half_width - defences.thickness / 4.0,
      ),
      toothed: true,
      stone: defences.stone,
    });

    let gatehouse = self.plan(BuildingKind::Gatehouse, &defences.style);
    let gate_z = half_depth + radius - gate_half_depth;

    self.fixed(gatehouse, -GATE_OFFSET, gate_z, 0.0);

    for side in [-1.0, 1.0] {
      self.tower(defences, -GATE_OFFSET + side * flank, half_depth, PI);
    }

    for (east, south) in [(1.0_f64, 1.0_f64), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
      // The tower's door looks along the diagonal to the middle of the place.
      let turn = (-east).atan2(-south);

      self.tower(defences, east * half_width, south * half_depth, turn);
    }

    let (west, east) = (-half_width, half_width);
    let (north, south) = (-half_depth, half_depth);

    self.interval_towers(defences, (west, north), (east, north), 0.0);
    self.interval_towers(defences, (east, north), (east, south), -FRAC_PI_2);
    self.interval_towers(defences, (west, north), (west, south), FRAC_PI_2);
    self.interval_towers(defences, (west, south), (-GATE_OFFSET - flank, south), PI);
    self.interval_towers(defences, (-GATE_OFFSET + flank, south), (east, south), PI);

    (half_depth - defences.thickness) - (gate_z - gate_half_depth)
  }

  /// Builds a stair up to the wall-walk against the inside of one wall of a ring: the
  /// wall that is on the `side` of the place, with the stair's middle `along` metres
  /// east (for the north and south walls) or south (for the east and west) of the
  /// ring's middle. It stands only where nothing is in its way.
  fn wall_stair(&mut self, defences: &Defences, side: Facing, along: f64) -> bool {
    let off = (STAIR_WIDTH + STAIR_PARAPET) / 2.0 + STAIR_JOINT;
    let inside = defences.inside();
    // A stair is built with its wall to its north: it is turned to bring that side to
    // the wall it climbs.
    let (x, z, turn) = match side {
      Facing::North => (along, inside.north + off, 0.0),
      Facing::South => (along, inside.south - off, PI),
      Facing::East => (inside.east - off, along, -FRAC_PI_2),
      Facing::West => (inside.west + off, along, FRAC_PI_2),
    };

    self.yard(
      YardItem::WallStair {
        height: defences.height,
        width: STAIR_WIDTH,
      },
      x,
      z,
      turn,
    )
  }

  /// Builds the stairs up to a ring's wall-walk on each of `sides`: one in the middle
  /// of the first stretch between towers on a north, east or west wall, and one each
  /// side of the gate on the south wall, halfway from its flanking tower to the corner. The towers' own
  /// stairs reach the walk too; these are the quick way up for the watch.
  pub(super) fn wall_stairs(&mut self, defences: &Defences, sides: &[Facing]) -> usize {
    let (gate_half_width, _) = self.half_size(BuildingKind::Gatehouse, &defences.style);
    let (radius, _) = self.half_size(BuildingKind::WallTower, &defences.style);
    let flank = gate_half_width + radius - FLANK_BITE;
    let mut built = 0;

    for &side in sides {
      let half = match side {
        Facing::North | Facing::South => defences.half_width,
        Facing::East | Facing::West => defences.half_depth,
      };
      let stretches = (half * 2.0 / TOWER_SPACING_MOST).ceil().max(1.0);
      let places = if side == Facing::South {
        vec![
          f64::midpoint(-half, -GATE_OFFSET - flank),
          f64::midpoint(half, -GATE_OFFSET + flank),
        ]
      } else {
        vec![-half + half / stretches]
      };

      for along in places {
        built += usize::from(self.wall_stair(defences, side, along));
      }
    }

    built
  }
}
