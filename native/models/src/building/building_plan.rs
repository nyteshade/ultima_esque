//! The one plan a building is built from, inside and out.

use crate::math::{Frame, Vec3};

use super::building_kind::BuildingKind;
use super::chimney::Chimney;
use super::footprint::Footprint;
use super::materials::Materials;
use super::opening::{Opening, WallRef};
use super::partition::{Axis, PARTITION_THICKNESS, Partition};
use super::placed::Placed;
use super::roof::Roof;
use super::room::Room;
use super::stair::Stair;
use super::wall_side::WallSide;

/// How far the ground floor stands above the ground outside, in metres: one step up, so
/// rain running across the yard stays out.
pub const FLOOR_RISE: f64 = 0.15;

/// How far the footing goes below the ground, in metres. A building stands on ground
/// that is only roughly level; half a metre keeps daylight from showing under a wall on
/// a slope of 1 in 10 across a 10 m house.
pub const FOOTING_DEPTH: f64 = 0.5;

/// How thick an upper floor is, joists and boards together, in metres: 7-inch joists
/// under inch boards.
pub const FLOOR_THICKNESS: f64 = 0.2;

/// The height below each floor over which a round tower's wall draws in to the next
/// storey's radius, in metres: a battered course, as the stages of a real tower have.
/// It is held to 0.4 m so that it starts above the heads of the doors and windows of the
/// lowest storey there is (2.6 m): an opening is then always cut in an upright wall.
pub const OFFSET_COURSE: f64 = 0.4;

/// The radius of the newel post a tower's stair winds round, in metres: a 9-inch stone
/// drum.
pub const NEWEL_RADIUS: f64 = 0.12;

/// Everything about a building that its outside, its inside and its collision must
/// agree on. The outside mesh and the inside mesh are both generated from this, so the
/// rooms are exactly the outline less the walls, each window is one hole seen from both
/// sides, and each door is a leaf cut to its opening.
///
/// All measures are metres in the building's own space: the middle of its outline over
/// the origin, the ground outside at y = 0, the front to the south (+z).
#[derive(Debug, Clone, PartialEq)]
pub struct BuildingPlan {
  /// What the building is.
  pub kind: BuildingKind,
  /// Its outline on the ground, over the outside faces of the walls.
  pub footprint: Footprint,
  /// The height of each storey from its floor to the floor above (or to the top of the
  /// wall, for the last), lowest first.
  pub storeys: Vec<f64>,
  /// How thick the outside walls are.
  pub wall_thickness: f64,
  /// The roof.
  pub roof: Roof,
  /// Every door, window and arch, in outside walls and inside ones.
  pub openings: Vec<Opening>,
  /// The inside walls.
  pub partitions: Vec<Partition>,
  /// The stairs.
  pub stairs: Vec<Stair>,
  /// The chimney, if there is one.
  pub chimney: Option<Chimney>,
  /// What it is all made of.
  pub materials: Materials,
  /// The rooms.
  pub rooms: Vec<Room>,
  /// The furniture, each piece where it stands.
  pub furniture: Vec<Placed>,
}

impl BuildingPlan {
  /// Height of a storey's floor above the ground outside. A storey past the last gives
  /// the top of the wall.
  #[must_use]
  pub fn floor_level(&self, storey: usize) -> f64 {
    FLOOR_RISE + self.storeys.iter().take(storey).sum::<f64>()
  }

  /// Height of the top of the outside walls above the ground: the eaves.
  #[must_use]
  pub fn eaves(&self) -> f64 {
    self.floor_level(self.storeys.len())
  }

  /// Height of the room in a storey, floor to the underside of what is over it.
  #[must_use]
  pub fn headroom(&self, storey: usize) -> f64 {
    let over = if storey + 1 < self.storeys.len() {
      FLOOR_THICKNESS
    } else {
      0.0
    };

    self.storeys.get(storey).copied().unwrap_or(0.0) - over
  }

  /// The outside radius of a round tower at a storey: it steps in evenly from the
  /// ground's radius to the top's, one step per floor. Zero for a rectangular building.
  #[must_use]
  pub fn storey_radius(&self, storey: usize) -> f64 {
    let Footprint::Round { radius, top_radius } = self.footprint else {
      return 0.0;
    };
    let steps = self.storeys.len().saturating_sub(1).max(1);
    let share = crate::number::real(storey.min(steps)) / crate::number::real(steps);

    radius + (top_radius - radius) * share
  }

  /// The inside of the outside walls on a storey, as (west, east, north, south) edges in
  /// metres: the outline less the wall thickness all round. For a round tower, the
  /// square that the inside circle touches.
  #[must_use]
  pub fn interior(&self, storey: usize) -> (f64, f64, f64, f64) {
    let (half_width, half_depth) = match self.footprint {
      Footprint::Rect { width, depth } => (width / 2.0, depth / 2.0),
      Footprint::Round { .. } => (self.storey_radius(storey), self.storey_radius(storey)),
    };
    let (x, z) = (
      half_width - self.wall_thickness,
      half_depth - self.wall_thickness,
    );

    (-x, x, -z, z)
  }

  /// How thick the wall an opening is cut through is, in metres.
  #[must_use]
  pub fn wall_depth(&self, opening: &Opening) -> f64 {
    match opening.wall {
      WallRef::Partition(_) => PARTITION_THICKNESS,
      WallRef::Outer(_) | WallRef::Round => self.wall_thickness,
    }
  }

  /// Half the angle a round tower's opening takes up, in radians: the angle whose chord
  /// across the inside face is the opening's width.
  #[must_use]
  pub fn half_angle(&self, opening: &Opening) -> f64 {
    let inside = (self.storey_radius(opening.storey) - self.wall_thickness).max(f64::MIN_POSITIVE);

    (opening.width / 2.0 / inside).clamp(0.0, 1.0).asin()
  }

  /// The frame an opening's door or window is built in: its origin at the middle of the
  /// opening's foot, x along the wall (to the right, seen from outside), y up, z out of
  /// the building. For an outside wall the origin lies on the wall's middle plane, or
  /// for an outside door near the outside face (see [`BuildingPlan::frame_shift`]); for
  /// a round tower, on the chord across the inside face, where a flat door meets both
  /// jambs. For a partition, "out" is south or east. `None` if the opening names a
  /// partition the plan does not have, or a kind of wall the outline does not have.
  #[must_use]
  pub fn opening_frame(&self, opening: &Opening) -> Option<Frame> {
    let foot = self.floor_level(opening.storey) + opening.sill;
    let (out, origin) = match (opening.wall, self.footprint) {
      (WallRef::Outer(side), Footprint::Rect { width, depth }) => {
        let reach = if side.runs_along_x() { depth } else { width } / 2.0
          - self.wall_thickness / 2.0
          + self.frame_shift(opening);
        let middle = side.outward() * reach;
        let along = if side.runs_along_x() {
          Vec3::X
        } else {
          Vec3::Z
        } * opening.along;

        (side.outward(), middle + along)
      }
      (WallRef::Round, Footprint::Round { .. }) => {
        let out = Vec3::Z.turned_y(opening.along);
        let inside = self.storey_radius(opening.storey) - self.wall_thickness;

        (out, out * (inside * self.half_angle(opening).cos()))
      }
      (WallRef::Partition(at), _) => {
        let partition = self.partitions.get(at)?;

        match partition.axis {
          Axis::AlongX => (Vec3::Z, Vec3::new(opening.along, 0.0, partition.at)),
          Axis::AlongZ => (Vec3::X, Vec3::new(partition.at, 0.0, opening.along)),
        }
      }
      _ => return None,
    };

    Some(Frame {
      x: Vec3::Y.cross(out),
      y: Vec3::Y,
      z: out,
      origin: origin + Vec3::Y * foot,
    })
  }

  /// The outside doors people come and go by, front door first: every doorway in an
  /// outside wall on the ground floor.
  pub fn entrances(&self) -> impl Iterator<Item = &Opening> + '_ {
    self.openings.iter().filter(|opening| {
      opening.storey == 0
        && opening.is_way_through()
        && !matches!(opening.wall, WallRef::Partition(_))
    })
  }

  /// The wall the front door is in, for a rectangular building.
  #[must_use]
  pub fn front(&self) -> WallSide {
    self
      .entrances()
      .find_map(|opening| match opening.wall {
        WallRef::Outer(side) => Some(side),
        _ => None,
      })
      .unwrap_or(WallSide::South)
  }
}
