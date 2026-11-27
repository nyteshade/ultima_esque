//! The walls, floors and inside walls of a building as a lattice with every opening cut.

use std::f64::consts::TAU;

use crate::number::real;
use crate::shape::Lattice;

use super::building_plan::{
  BuildingPlan, FLOOR_RISE, FLOOR_THICKNESS, FOOTING_DEPTH, NEWEL_RADIUS, OFFSET_COURSE,
};
use super::opening::{Opening, WallRef};
use super::partition::{Axis, PARTITION_THICKNESS};
use super::stair::STAIR_WIDTH;
use super::stairwell::Stairwell;
use super::wall_side::WallSide;

/// Thickness of the boards of an upper floor of a rectangular building, in metres: the
/// part of [`FLOOR_THICKNESS`] that is a solid sheet. The joists under them, which make
/// up the rest, are timbers of their own with air between (see
/// [`BuildingPlan::floor_joists`]).
pub(super) const BOARDS_THICKNESS: f64 = 0.03;

/// How much of a building the shell is built with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ShellCare {
  /// Everything: openings, floors, inside walls.
  Whole,
  /// The outside walls with their openings and nothing inside: seen from far off.
  Hollow,
  /// The outside walls with no openings: the stand-in for the horizon.
  Blank,
}

impl BuildingPlan {
  /// The two ends of an opening up its wall: its foot and its head above the ground.
  pub(super) fn opening_rise(&self, opening: &Opening) -> (f64, f64) {
    let foot = self.floor_level(opening.storey) + opening.sill;

    (foot, foot + opening.height)
  }

  /// The height an inside wall on `storey` stands from and to: its floor, and the
  /// underside of the boards of the floor above (it stands up between the joists) or
  /// the top of the outside walls.
  fn partition_rise(&self, storey: usize) -> (f64, f64) {
    let floor = self.floor_level(storey);

    let over = if storey + 1 < self.storeys.len() {
      BOARDS_THICKNESS
    } else {
      0.0
    };

    (
      floor,
      floor + self.storeys.get(storey).copied().unwrap_or(0.0) - over,
    )
  }

  /// The shell of a rectangular building as a lattice whose axes are east, up and south.
  pub(super) fn rect_lattice(&self, width: f64, depth: f64, care: ShellCare) -> Lattice {
    let (half_width, half_depth, wall) = (width / 2.0, depth / 2.0, self.wall_thickness);
    let top = self.eaves();
    let whole = care == ShellCare::Whole;
    let wells = if whole { self.stairwells() } else { Vec::new() };
    let mut xs = vec![
      -half_width,
      -half_width + wall,
      half_width - wall,
      half_width,
    ];
    let mut ys = vec![-FOOTING_DEPTH, FLOOR_RISE, top];
    let mut zs = vec![
      -half_depth,
      -half_depth + wall,
      half_depth - wall,
      half_depth,
    ];
    let openings = self.openings.iter().filter(|opening| match opening.wall {
      WallRef::Outer(_) => care != ShellCare::Blank,
      WallRef::Partition(_) => whole,
      WallRef::Round => false,
    });

    if whole {
      for storey in 1..self.storeys.len() {
        ys.extend([
          self.floor_level(storey) - BOARDS_THICKNESS,
          self.floor_level(storey),
        ]);
      }

      for partition in &self.partitions {
        let band = [
          partition.at - PARTITION_THICKNESS / 2.0,
          partition.at + PARTITION_THICKNESS / 2.0,
        ];
        let (along, across) = match partition.axis {
          Axis::AlongX => (&mut xs, &mut zs),
          Axis::AlongZ => (&mut zs, &mut xs),
        };

        along.extend([partition.from, partition.to]);
        across.extend(band);
        ys.extend(<[f64; 2]>::from(self.partition_rise(partition.storey)));
      }

      for well in &wells {
        if let Stairwell::Rect {
          west,
          east,
          north,
          south,
          ..
        } = *well
        {
          xs.extend([west, east]);
          zs.extend([north, south]);
        }
      }
    }

    for opening in openings.clone() {
      let runs_along_x = match opening.wall {
        WallRef::Outer(side) => side.runs_along_x(),
        WallRef::Partition(at) => self
          .partitions
          .get(at)
          .is_some_and(|p| p.axis == Axis::AlongX),
        WallRef::Round => continue,
      };

      if runs_along_x { &mut xs } else { &mut zs }.extend(<[f64; 2]>::from(opening.span()));
      ys.extend(<[f64; 2]>::from(self.opening_rise(opening)));
    }

    let mut lattice = Lattice::new(&xs, &ys, &zs);
    let (all_x, all_z) = ((-half_width, half_width), (-half_depth, half_depth));
    let rise = (-FOOTING_DEPTH, top);

    lattice.fill(all_x, (-FOOTING_DEPTH, FLOOR_RISE), all_z);
    lattice.fill(all_x, rise, (-half_depth, -half_depth + wall));
    lattice.fill(all_x, rise, (half_depth - wall, half_depth));
    lattice.fill((-half_width, -half_width + wall), rise, all_z);
    lattice.fill((half_width - wall, half_width), rise, all_z);

    if whole {
      for storey in 1..self.storeys.len() {
        let floor = self.floor_level(storey);
        let slab = (floor - BOARDS_THICKNESS, floor);

        lattice.fill(all_x, slab, all_z);

        for well in &wells {
          if let Stairwell::Rect {
            storey: holed,
            west,
            east,
            north,
            south,
          } = *well
            && holed == storey
          {
            lattice.cut((west, east), slab, (north, south));
          }
        }
      }

      for partition in &self.partitions {
        let band = (
          partition.at - PARTITION_THICKNESS / 2.0,
          partition.at + PARTITION_THICKNESS / 2.0,
        );
        let run = (partition.from, partition.to);
        let rise = self.partition_rise(partition.storey);

        match partition.axis {
          Axis::AlongX => lattice.fill(run, rise, band),
          Axis::AlongZ => lattice.fill(band, rise, run),
        }
      }
    }

    for opening in openings {
      let (span, rise) = (opening.span(), self.opening_rise(opening));

      match opening.wall {
        WallRef::Outer(WallSide::South) => lattice.cut(span, rise, (half_depth - wall, half_depth)),
        WallRef::Outer(WallSide::North) => {
          lattice.cut(span, rise, (-half_depth, -half_depth + wall))
        }
        WallRef::Outer(WallSide::East) => lattice.cut((half_width - wall, half_width), rise, span),
        WallRef::Outer(WallSide::West) => {
          lattice.cut((-half_width, -half_width + wall), rise, span)
        }
        WallRef::Partition(at) => {
          if let Some(partition) = self.partitions.get(at) {
            let band = (
              partition.at - PARTITION_THICKNESS / 2.0,
              partition.at + PARTITION_THICKNESS / 2.0,
            );

            match partition.axis {
              Axis::AlongX => lattice.cut(span, rise, band),
              Axis::AlongZ => lattice.cut(band, rise, span),
            }
          }
        }
        WallRef::Round => {}
      }
    }

    lattice
  }

  /// The outside radius of a round tower's wall at a height above the ground: each
  /// storey's own radius, eased to the next one's over the [`OFFSET_COURSE`] under each
  /// floor.
  #[must_use]
  pub fn radius_at(&self, height: f64) -> f64 {
    let last = self.storeys.len().saturating_sub(1);

    for storey in 0..last {
      let above = self.floor_level(storey + 1);

      if height < above {
        let eased = ((height - (above - OFFSET_COURSE)) / OFFSET_COURSE).clamp(0.0, 1.0);
        let (here, next) = (self.storey_radius(storey), self.storey_radius(storey + 1));

        return here + (next - here) * eased;
      }
    }

    self.storey_radius(last)
  }

  /// The shell of a round tower as a lattice whose axes are the angle from the front
  /// (growing toward the east), the height, and the radius at the ground. `sides` is how
  /// many flat faces the round wall has.
  pub(super) fn round_lattice(&self, radius: f64, sides: usize, care: ShellCare) -> Lattice {
    let (wall, top) = (self.wall_thickness, self.eaves());
    let whole = care == ShellCare::Whole;
    let wells = if whole { self.stairwells() } else { Vec::new() };
    let mut angles: Vec<f64> = (0..sides)
      .map(|side| TAU * real(side) / real(sides))
      .collect();
    let mut ys = vec![-FOOTING_DEPTH, FLOOR_RISE, top];
    let openings = self
      .openings
      .iter()
      .filter(|opening| opening.wall == WallRef::Round && care != ShellCare::Blank);

    for storey in 1..self.storeys.len() {
      let floor = self.floor_level(storey);

      ys.extend([floor - OFFSET_COURSE, floor]);

      if whole {
        ys.push(floor - FLOOR_THICKNESS);
      }
    }

    for opening in openings.clone() {
      let half = self.half_angle(opening);

      angles.extend([
        (opening.along - half).rem_euclid(TAU),
        (opening.along + half).rem_euclid(TAU),
      ]);
      ys.extend(<[f64; 2]>::from(self.opening_rise(opening)));
    }

    for well in &wells {
      if let Stairwell::Sector { from, to, .. } = *well {
        angles.extend([from.rem_euclid(TAU), to.rem_euclid(TAU)]);
      }
    }

    // A stair's hole in a floor is as wide as the stair, against the wall.
    let ring = (radius - wall - STAIR_WIDTH, radius - wall);
    let mut lattice = Lattice::wrapping(
      &angles,
      &ys,
      &[NEWEL_RADIUS, ring.0, radius - wall, radius],
      TAU,
    );
    let (round, band, floor) = (
      (-1.0, TAU + 1.0),
      (radius - wall, radius),
      (NEWEL_RADIUS, radius - wall),
    );

    lattice.fill(round, (-FOOTING_DEPTH, top), band);
    lattice.fill(round, (-FOOTING_DEPTH, FLOOR_RISE), floor);

    if whole {
      for storey in 1..self.storeys.len() {
        let level = self.floor_level(storey);
        let slab = (level - FLOOR_THICKNESS, level);

        lattice.fill(round, slab, floor);

        for well in &wells {
          if let Stairwell::Sector {
            storey: holed,
            from,
            to,
          } = *well
            && holed == storey
          {
            // Bring the wedge's start into one turn; its end may then run past the seam,
            // which the lattice allows.
            let start = from.rem_euclid(TAU);

            lattice.cut((start, start + (to - from)), slab, ring);
          }
        }
      }
    }

    for opening in openings {
      let half = self.half_angle(opening);
      let middle = opening.along.rem_euclid(TAU);

      lattice.cut(
        (middle - half, middle + half),
        self.opening_rise(opening),
        band,
      );
    }

    lattice
  }
}
