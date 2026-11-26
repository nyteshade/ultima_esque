//! The holes stairs come up through.

use std::f64::consts::TAU;

use crate::number::real;

use super::building_plan::BuildingPlan;
use super::footprint::Footprint;
use super::stair::{STAIR_WIDTH, STEP_GOING, STEP_RISE, Stair};
use super::wall_side::WallSide;

/// The headroom a stair needs under the floor it climbs through, in metres: 2.0, the
/// figure building codes settle on, a head above the 1.75 m avatar.
pub const STAIR_HEADROOM: f64 = 2.0;

/// The hole a stair comes up through, in the floor of the storey it arrives at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stairwell {
  /// A rectangle, by its edges in metres.
  Rect {
    /// The storey whose floor has the hole.
    storey: usize,
    /// West edge.
    west: f64,
    /// East edge.
    east: f64,
    /// North edge.
    north: f64,
    /// South edge.
    south: f64,
  },
  /// A wedge of a round tower's floor, between two angles in radians.
  Sector {
    /// The storey whose floor has the hole.
    storey: usize,
    /// Angle where the hole starts.
    from: f64,
    /// Angle where it ends, greater than `from`.
    to: f64,
  },
}

/// One storey of a spiral stair: where it starts and how far round it goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpiralFlight {
  /// The storey it climbs from.
  pub storey: usize,
  /// Angle of its first step, in radians.
  pub start: f64,
  /// How many steps it has.
  pub steps: usize,
  /// The angle each step turns through.
  pub step_angle: f64,
  /// The rise of each step, in metres.
  pub rise: f64,
  /// Radius of the outer end of the top tread, in metres: the inside of the wall of the
  /// storey the flight arrives at.
  pub reach: f64,
  /// Radius of the outer end of the bottom tread, in metres: the inside of the wall of
  /// the storey the flight leaves. A tower that narrows upward has a wider foot.
  pub foot_reach: f64,
}

impl BuildingPlan {
  /// How many steps climb a storey, and the rise of each: the storey's height shared
  /// among whole steps no taller than [`STEP_RISE`].
  #[must_use]
  pub fn steps_of(&self, storey: usize) -> (usize, f64) {
    let height = self.storeys.get(storey).copied().unwrap_or(0.0);
    let steps = crate::number::whole((height / STEP_RISE).ceil()).max(1);

    (steps, height / real(steps))
  }

  /// Each storey's flight of the stair that winds up the inside of a round tower's
  /// wall, lowest first. Each
  /// flight starts where the one below arrived. Empty for a plan with no spiral stair.
  #[must_use]
  pub fn spiral_flights(&self) -> Vec<SpiralFlight> {
    let Some(mut start) = self.stairs.iter().find_map(|stair| match stair {
      Stair::Spiral { start } => Some(*start),
      Stair::Straight { .. } => None,
    }) else {
      return Vec::new();
    };

    (0..self.storeys.len().saturating_sub(1))
      .map(|storey| {
        let (steps, rise) = self.steps_of(storey);
        // The radius the treads must fit inside is the narrower of this storey's and the
        // next one's, since the flight ends in the storey above.
        let reach = self.storey_radius(storey + 1) - self.wall_thickness;
        // A tread is walked along its middle, where its going must be a full step.
        let walked = reach - STAIR_WIDTH / 2.0;
        let flight = SpiralFlight {
          storey,
          start,
          steps,
          step_angle: STEP_GOING / walked,
          rise,
          reach,
          foot_reach: self.storey_radius(storey) - self.wall_thickness,
        };

        start += flight.step_angle * real(steps);
        flight
      })
      .collect()
  }

  /// Every hole a stair comes up through.
  #[must_use]
  pub fn stairwells(&self) -> Vec<Stairwell> {
    let mut wells = Vec::new();

    for stair in &self.stairs {
      if let Stair::Straight {
        from_storey,
        foot_x,
        foot_z,
        toward,
      } = *stair
      {
        let (steps, _) = self.steps_of(from_storey);
        let run = real(steps) * STEP_GOING;
        let half = STAIR_WIDTH / 2.0;
        let (west, east, north, south) = match toward {
          WallSide::South => (foot_x - half, foot_x + half, foot_z, foot_z + run),
          WallSide::North => (foot_x - half, foot_x + half, foot_z - run, foot_z),
          WallSide::East => (foot_x, foot_x + run, foot_z - half, foot_z + half),
          WallSide::West => (foot_x - run, foot_x, foot_z - half, foot_z + half),
        };

        wells.push(Stairwell::Rect {
          storey: from_storey + 1,
          west,
          east,
          north,
          south,
        });
      }
    }

    if matches!(self.footprint, Footprint::Round { .. }) {
      for flight in self.spiral_flights() {
        let sweep = flight.step_angle * real(flight.steps);
        // Only the top of the flight, where a climber's head would meet the floor above,
        // needs the floor cut away; a hole is never more than most of a turn.
        let needed = (STAIR_HEADROOM / self.storeys[flight.storey]).min(1.0) * sweep;
        let open = needed.min(TAU * WIDEST_WELL_SHARE);

        wells.push(Stairwell::Sector {
          storey: flight.storey + 1,
          from: flight.start + sweep - open,
          to: flight.start + sweep,
        });
      }
    }

    wells
  }
}

/// The most of a round floor a stair's hole may take, as a share of a full turn: three
/// quarters leaves a quarter of the floor to stand on at the top of the flight.
const WIDEST_WELL_SHARE: f64 = 0.75;
