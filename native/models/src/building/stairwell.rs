//! The holes stairs come up through.

use std::f64::consts::TAU;

use crate::number::real;

use super::building_plan::{BuildingPlan, FLOOR_THICKNESS};
use super::footprint::Footprint;
use super::stair::{Flight, LADDER_GOING, STAIR_WIDTH, STEP_GOING, STEP_RISE, Stair};
use super::stair_colliders::LANDING;
use super::standing_room::WALKER_RADIUS;
use super::wall_side::WallSide;

/// The headroom a stair needs under the floor it climbs through, in metres: 2.0, the
/// figure building codes settle on, a head above the 1.75 m avatar.
pub const STAIR_HEADROOM: f64 = 2.0;

/// How far beyond a climber's own radius the floor over a winding stair is cut back, in
/// metres along the stair: a hand's breadth and a half.
const HEAD_LEAD: f64 = 0.15;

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
  /// The part of a round tower's floor over its winding stair, between two angles in
  /// radians: the hole is as wide as the stair, from the wall inward; the floor inside
  /// it is whole.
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

impl SpiralFlight {
  /// The angle from an end of the flight to the middle of the landing beside it, in
  /// radians: a [`LANDING`] along the line the treads are walked on. The ring is level
  /// for at least twice that between two flights.
  #[must_use]
  pub fn landing_angle(&self) -> f64 {
    LANDING / (self.reach - STAIR_WIDTH / 2.0)
  }

  /// The radius of the line the treads are walked along, in metres: their middle.
  #[must_use]
  pub fn walked(&self) -> f64 {
    self.reach - STAIR_WIDTH / 2.0
  }

  /// The angle the flight ends at, in radians.
  #[must_use]
  pub fn end(&self) -> f64 {
    self.start + self.step_angle * real(self.steps)
  }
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
      Stair::Straight { .. } | Stair::Ladder { .. } => None,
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

        // Between two flights the ring is left level for a landing: a walker steps off
        // the stair there, or on to the next flight. The next flight starts as far
        // round as leaves it ending where this one's hole in the floor begins, so all
        // the floor the stairs leave free on that storey is one piece, the landing; in
        // a tower too narrow for that, a landing's least length on.
        let sweep = flight.step_angle * real(steps);
        let next = self.steps_of(storey + 1).0;
        let next_walked = self.storey_radius(storey + 2) - self.wall_thickness - STAIR_WIDTH / 2.0;
        let next_sweep = STEP_GOING / next_walked.max(STAIR_WIDTH / 2.0) * real(next);
        let free = TAU - self.well_open(&flight) - next_sweep;

        start += sweep + free.max(flight.landing_angle() * 2.0);
        flight
      })
      .collect()
  }

  /// Every stair and ladder that runs straight along the floor, with how far it runs: a
  /// stair a going for each step, a ladder its fixed going.
  pub(super) fn flights(&self) -> Vec<Flight> {
    self
      .stairs
      .iter()
      .filter_map(|stair| match *stair {
        Stair::Straight {
          from_storey,
          foot_x,
          foot_z,
          toward,
        } => Some(Flight {
          from_storey,
          foot_x,
          foot_z,
          toward,
          run: real(self.steps_of(from_storey).0) * STEP_GOING,
          ladder: false,
        }),
        Stair::Ladder {
          from_storey,
          foot_x,
          foot_z,
          toward,
        } => Some(Flight {
          from_storey,
          foot_x,
          foot_z,
          toward,
          run: LADDER_GOING,
          ladder: true,
        }),
        Stair::Spiral { .. } => None,
      })
      .collect()
  }

  /// How far round a winding flight's hole in the floor above reaches back from the
  /// flight's end, in radians.
  fn well_open(&self, flight: &SpiralFlight) -> f64 {
    let sweep = flight.step_angle * real(flight.steps);
    // Only the top of the flight, where a climber's head would meet the floor above,
    // needs the floor cut away: from where the treads come within the headroom of
    // the floor's underside, and a body's reach before that (a climber's shoulders
    // lead its feet by its own radius and a hand's breadth, which up the stair is
    // that many goings' rises). A hole is never more than most of a turn.
    let lead = (WALKER_RADIUS + HEAD_LEAD) / STEP_GOING * flight.rise;
    let clear = STAIR_HEADROOM + FLOOR_THICKNESS + lead;
    let height = self.storeys.get(flight.storey).copied().unwrap_or(clear);
    let needed = (clear / height).min(1.0) * sweep;

    needed.min(TAU * WIDEST_WELL_SHARE)
  }

  /// Every hole a stair comes up through.
  #[must_use]
  pub fn stairwells(&self) -> Vec<Stairwell> {
    let mut wells = Vec::new();

    for flight in self.flights() {
      let half = STAIR_WIDTH / 2.0;
      let Flight {
        foot_x,
        foot_z,
        run,
        ..
      } = flight;
      let (west, east, north, south) = match flight.toward {
        WallSide::South => (foot_x - half, foot_x + half, foot_z, foot_z + run),
        WallSide::North => (foot_x - half, foot_x + half, foot_z - run, foot_z),
        WallSide::East => (foot_x, foot_x + run, foot_z - half, foot_z + half),
        WallSide::West => (foot_x - run, foot_x, foot_z - half, foot_z + half),
      };

      wells.push(Stairwell::Rect {
        storey: flight.from_storey + 1,
        west,
        east,
        north,
        south,
      });
    }

    if matches!(self.footprint, Footprint::Round { .. }) {
      for flight in self.spiral_flights() {
        let sweep = flight.step_angle * real(flight.steps);
        let open = self.well_open(&flight);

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
