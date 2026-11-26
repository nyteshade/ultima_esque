//! Where stairs are in a walker's way, and where a walker gets on and off them.

use crate::model::{Collider, ColliderShape};
use crate::number::{nearest, real};

use super::building_plan::BuildingPlan;
use super::stair::{STAIR_WIDTH, STEP_GOING, Stair};
use super::stairwell::Stairwell;
use super::wall_side::WallSide;

/// How far beyond the end of a flight a walker stands when stepping on or off it, in
/// metres: a landing of two treads and a bit, room to turn.
pub const LANDING: f64 = 0.6;

/// The widest piece of a round tower's stair one straight collider stands for, in
/// radians: a tenth of a radian keeps the piece within a centimetre of the curve.
const LARGEST_STAIR_ARC: f64 = 0.2;

impl BuildingPlan {
  /// A stretch of a round tower's wall-hugging stair, between two angles, as straight
  /// collision pieces across the stair's width.
  fn stair_arc(&self, storey: usize, from: f64, to: f64, colliders: &mut Vec<Collider>) {
    let inside = self.storey_radius(storey) - self.wall_thickness;
    let middle = inside - STAIR_WIDTH / 2.0;
    let pieces = nearest(((to - from) / LARGEST_STAIR_ARC).ceil()).max(1);
    let arc = (to - from) / real(pieces);

    for piece in 0..pieces {
      let angle = from + arc * (real(piece) + 0.5);

      colliders.push(Collider {
        x: middle * angle.sin(),
        z: middle * angle.cos(),
        turn: angle,
        shape: ColliderShape::Rect {
          half_width: inside * (arc / 2.0).tan(),
          half_depth: STAIR_WIDTH / 2.0,
        },
        base: self.floor_level(storey),
        height: self.storeys.get(storey).copied().unwrap_or(0.0),
      });
    }
  }

  /// What of the stairs stands in a walker's way on one storey: each flight that climbs
  /// from it, and each hole a flight from below comes up through. A walker goes round
  /// these and steps onto a flight at its foot.
  #[must_use]
  pub fn stair_colliders(&self, storey: usize) -> Vec<Collider> {
    let mut colliders = Vec::new();
    let (base, height) = (
      self.floor_level(storey),
      self.storeys.get(storey).copied().unwrap_or(0.0),
    );

    for well in self.stairwells() {
      match well {
        Stairwell::Rect {
          storey: holed,
          west,
          east,
          north,
          south,
        } if holed == storey || holed == storey + 1 => {
          // The hole in the floor above lies over the flight on the floor below: the
          // same rectangle blocks both.
          colliders.push(Collider {
            base,
            height,
            ..Collider::rect(
              (west + east) / 2.0,
              (north + south) / 2.0,
              (east - west) / 2.0,
              (south - north) / 2.0,
              height,
            )
          });
        }
        Stairwell::Sector {
          storey: holed,
          from,
          to,
        } if holed == storey => {
          self.stair_arc(storey, from, to, &mut colliders);
        }
        _ => {}
      }
    }

    for flight in self.spiral_flights() {
      if flight.storey == storey {
        let sweep = flight.step_angle * real(flight.steps);

        self.stair_arc(storey, flight.start, flight.start + sweep, &mut colliders);
      }
    }

    colliders
  }

  /// Where a walker stands at the foot of each flight that climbs from a storey, as
  /// (x, z).
  #[must_use]
  pub fn stair_feet(&self, storey: usize) -> Vec<(f64, f64)> {
    let mut feet = Vec::new();

    for stair in &self.stairs {
      if let Stair::Straight {
        from_storey,
        foot_x,
        foot_z,
        toward,
      } = *stair
        && from_storey == storey
      {
        let back = toward.outward() * -LANDING;

        feet.push((foot_x + back.x, foot_z + back.z));
      }
    }

    for flight in self.spiral_flights() {
      if flight.storey == storey {
        feet.push(self.beside_stair(storey, flight.start));
      }
    }

    feet
  }

  /// Where a walker stands at the head of each flight that arrives at a storey, as
  /// (x, z).
  #[must_use]
  pub fn stair_heads(&self, storey: usize) -> Vec<(f64, f64)> {
    let mut heads = Vec::new();

    for stair in &self.stairs {
      if let Stair::Straight {
        from_storey,
        foot_x,
        foot_z,
        toward,
      } = *stair
        && from_storey + 1 == storey
      {
        let (steps, _) = self.steps_of(from_storey);
        let on = toward.outward() * (real(steps) * STEP_GOING + LANDING);

        heads.push((foot_x + on.x, foot_z + on.z));
      }
    }

    for flight in self.spiral_flights() {
      if flight.storey + 1 == storey {
        let end = flight.start + flight.step_angle * real(flight.steps);

        // Where another flight goes on up from here, a walker steps off sideways toward
        // the middle of the floor; at the top floor they walk on round, clear of the hole.
        if storey + 1 < self.storeys.len() {
          heads.push(self.beside_stair(storey, end));
        } else {
          let walked = self.storey_radius(storey) - self.wall_thickness - STAIR_WIDTH / 2.0;
          let on = end + (LANDING + STAIR_WIDTH / 2.0) / walked;

          heads.push((walked * on.sin(), walked * on.cos()));
        }
      }
    }

    heads
  }

  /// The point on a round tower's floor just inside its wall-hugging stair at `angle`:
  /// where a walker steps sideways onto or off a tread.
  fn beside_stair(&self, storey: usize, angle: f64) -> (f64, f64) {
    let reach = self.storey_radius(storey) - self.wall_thickness - STAIR_WIDTH - LANDING;

    (reach * angle.sin(), reach * angle.cos())
  }

  /// The wall a straight flight on this storey runs toward, if there is one: a room is
  /// furnished round it.
  #[must_use]
  pub fn flight_toward(&self, storey: usize) -> Option<WallSide> {
    self.stairs.iter().find_map(|stair| match *stair {
      Stair::Straight {
        from_storey,
        toward,
        ..
      } if from_storey == storey => Some(toward),
      _ => None,
    })
  }
}
