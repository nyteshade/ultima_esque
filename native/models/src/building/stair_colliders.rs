//! Where stairs are in a walker's way, and where a walker gets on and off them.

use crate::model::{Collider, ColliderShape};
use crate::number::{nearest, real};

use super::building_plan::BuildingPlan;
use super::climb::ClimbKind;
use super::stair::STAIR_WIDTH;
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

    // A winding flight's treads are slabs let into the wall, open beneath: each blocks
    // from its own underside up, so that what is low enough stands under the higher
    // ones, and a walker passes under those above its head.
    for climb in self.climbs() {
      if climb.kind == ClimbKind::Spiral && climb.from_storey == storey {
        colliders.extend(climb.treads);
        colliders.extend(
          climb
            .guards
            .into_iter()
            .filter(|guard| guard.base < base + height),
        );
      }
    }

    colliders
  }

  /// Where a walker stands at the foot of each flight that climbs from a storey, as
  /// (x, z).
  #[must_use]
  pub fn stair_feet(&self, storey: usize) -> Vec<(f64, f64)> {
    let mut feet = Vec::new();

    for flight in self.flights() {
      if flight.from_storey == storey {
        let back = flight.toward.outward() * -LANDING;

        feet.push((flight.foot_x + back.x, flight.foot_z + back.z));
      }
    }

    for flight in self.spiral_flights() {
      if flight.storey == storey {
        // On the ring the treads are walked along, a landing before the first tread.
        let (at, walked) = (flight.start - flight.landing_angle(), flight.walked());

        feet.push((walked * at.sin(), walked * at.cos()));
      }
    }

    feet
  }

  /// Where a walker stands at the head of each flight that arrives at a storey, as
  /// (x, z).
  #[must_use]
  pub fn stair_heads(&self, storey: usize) -> Vec<(f64, f64)> {
    let mut heads = Vec::new();

    for flight in self.flights() {
      if flight.from_storey + 1 == storey {
        let on = flight.toward.outward() * (flight.run + LANDING);

        heads.push((flight.foot_x + on.x, flight.foot_z + on.z));
      }
    }

    for flight in self.spiral_flights() {
      if flight.storey + 1 == storey {
        // On the ring, a landing past the last tread: clear of the hole, and before the
        // first tread of the flight that goes on up.
        let (at, walked) = (flight.end() + flight.landing_angle(), flight.walked());

        heads.push((walked * at.sin(), walked * at.cos()));
      }
    }

    heads
  }

  /// The wall a straight flight on this storey runs toward, if there is one: a room is
  /// furnished round it.
  #[must_use]
  pub fn flight_toward(&self, storey: usize) -> Option<WallSide> {
    self
      .flights()
      .into_iter()
      .find(|flight| flight.from_storey == storey)
      .map(|flight| flight.toward)
  }
}
