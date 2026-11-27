//! Every way up in a building, worked out from its plan.

use crate::math::Vec3;
use crate::model::{Collider, ColliderShape};
use crate::number::{real, whole};

use super::building_plan::BuildingPlan;
use super::climb::{Climb, ClimbKind};
use super::flight_mesh::{NEWEL, RAIL_HEIGHT};
use super::solids::SEAM;
use super::stair::{Flight, LADDER_RISE, STAIR_WIDTH};
use super::stair_colliders::LANDING;
use super::stairs_mesh::TREAD_THICKNESS;
use super::stairwell::{SpiralFlight, Stairwell};
use super::wall_side::WallSide;

/// Half the thickness of a balustrade as a walker meets it, in metres: a handrail 6 cm
/// wide.
pub(super) const GUARD_HALF: f64 = 0.03;

/// How many places along a winding stair's landing its walking line is given at: four
/// keep the line within a centimetre of the ring in the narrowest tower.
const LANDING_PLACES: usize = 4;

impl BuildingPlan {
  /// Every way up in the building, lowest first: each straight stair and ladder, and
  /// each storey's flight of a tower's winding stair.
  #[must_use]
  pub fn climbs(&self) -> Vec<Climb> {
    let mut climbs: Vec<Climb> = self
      .flights()
      .iter()
      .map(|flight| self.straight_climb(flight))
      .collect();

    climbs.extend(
      self
        .spiral_flights()
        .iter()
        .map(|flight| self.spiral_climb(flight)),
    );
    climbs.sort_by_key(|climb| climb.from_storey);
    climbs
  }

  /// A straight stair or a ladder as a way up.
  fn straight_climb(&self, flight: &Flight) -> Climb {
    let floor = self.floor_level(flight.from_storey);
    let height = self.storeys.get(flight.from_storey).copied().unwrap_or(0.0);
    let steps = if flight.ladder {
      whole((height / LADDER_RISE).ceil()).max(1)
    } else {
      self.steps_of(flight.from_storey).0
    };
    let (rise, going, run) = (height / real(steps), flight.run / real(steps), flight.run);
    let along_x = matches!(flight.toward, WallSide::East | WallSide::West);
    let on = flight.toward.outward();
    let across = if along_x { Vec3::Z } else { Vec3::X };
    let foot = Vec3::new(flight.foot_x, 0.0, flight.foot_z);
    let half = STAIR_WIDTH / 2.0;
    // A box square to the flight: `along` and `aside` are its middle, the halves its
    // size along and across the flight.
    let boxed = |along: f64, aside: f64, half_along: f64, half_aside: f64, base: f64, tall: f64| {
      let middle = foot + on * along + across * aside;
      let (half_width, half_depth) = if along_x {
        (half_along, half_aside)
      } else {
        (half_aside, half_along)
      };

      Collider {
        x: middle.x,
        z: middle.z,
        turn: 0.0,
        shape: ColliderShape::Rect {
          half_width,
          half_depth,
        },
        base,
        height: tall,
      }
    };
    let rail = half - NEWEL / 2.0;
    let mut guards = Vec::new();
    // The walker keeps to the middle of what is left between a wall and a rail.
    let mut clear = (-half, half);

    for side in [-1.0, 1.0] {
      // The handrail up an open side of the flight, which stands on as the guard of the
      // hole above where that is open too; or the hole's guard alone, where the side is
      // walled below and open above (a dog-leg's spine wall).
      let (flight_open, hole_open) = (
        self.flight_side_is_open(flight, side),
        self.hole_side_is_open(flight, side),
      );

      if flight_open || hole_open {
        let (base, top) = (
          if flight_open { floor } else { floor + height },
          if hole_open {
            floor + height + RAIL_HEIGHT
          } else {
            floor + height
          },
        );

        // A guard alone stands just outside the hole, on the floor over the wall.
        let aside = if flight_open { rail } else { half + GUARD_HALF };

        guards.push(boxed(
          run / 2.0,
          side * aside,
          run / 2.0,
          GUARD_HALF,
          base,
          top - base,
        ));
      }

      if flight_open {
        if side < 0.0 {
          clear.0 = -rail + GUARD_HALF;
        } else {
          clear.1 = rail - GUARD_HALF;
        }
      }
    }

    guards.push(boxed(
      NEWEL / 2.0,
      0.0,
      GUARD_HALF,
      half,
      floor + height,
      RAIL_HEIGHT,
    ));

    let aside = f64::midpoint(clear.0, clear.1);
    let at = |along: f64, up: f64| foot + on * along + across * aside + Vec3::Y * (floor + up);
    let mut line = vec![at(-LANDING, 0.0)];

    line.extend((1..=steps).map(|step| at(going * (real(step) - 0.5), rise * real(step))));
    line.push(at(run + LANDING, height));

    let (west, east, north, south) = match flight.toward {
      WallSide::South => (foot.x - half, foot.x + half, foot.z, foot.z + run),
      WallSide::North => (foot.x - half, foot.x + half, foot.z - run, foot.z),
      WallSide::East => (foot.x, foot.x + run, foot.z - half, foot.z + half),
      WallSide::West => (foot.x - run, foot.x, foot.z - half, foot.z + half),
    };

    Climb {
      kind: if flight.ladder {
        ClimbKind::Ladder
      } else {
        ClimbKind::Stair
      },
      from_storey: flight.from_storey,
      steps,
      rise,
      going,
      width: clear.1 - clear.0,
      line,
      treads: (1..=steps)
        .map(|step| {
          // Each tread runs a seam's width on under the next, so there is no line
          // between two treads with neither underfoot.
          boxed(
            going * (real(step) - 0.5) + SEAM / 2.0,
            0.0,
            going / 2.0 + SEAM / 2.0,
            half,
            floor,
            rise * real(step),
          )
        })
        .collect(),
      guards,
      well: Stairwell::Rect {
        storey: flight.from_storey + 1,
        west,
        east,
        north,
        south,
      },
    }
  }

  /// One storey's flight of a tower's winding stair as a way up.
  fn spiral_climb(&self, flight: &SpiralFlight) -> Climb {
    let floor = self.floor_level(flight.storey);
    let height = self.storeys.get(flight.storey).copied().unwrap_or(0.0);
    let (outer, inner) = (flight.reach, flight.reach - STAIR_WIDTH);
    let walked = flight.walked();
    // A piece of the ring between two radii, `turn` wide about `angle`, as a straight
    // outline that reaches the ring's sides at the radius `fitted`: a tread's at its
    // outer end, so that treads overlap and none leaves a gap; a rail's at its own
    // radius, so that it ends where the flight does.
    let piece = |angle: f64, turn: f64, radii: (f64, f64), fitted: f64, base: f64, tall: f64| {
      let middle = f64::midpoint(radii.0, radii.1);

      Collider {
        x: middle * angle.sin(),
        z: middle * angle.cos(),
        turn: angle,
        shape: ColliderShape::Rect {
          half_width: fitted * (turn / 2.0).tan(),
          half_depth: (radii.1 - radii.0) / 2.0,
        },
        base,
        height: tall,
      }
    };
    let middle_of = |step: usize| flight.start + flight.step_angle * (real(step) + 0.5);
    let treads: Vec<Collider> = (0..flight.steps)
      .map(|step| {
        // A slab let into the wall, open beneath.
        let top = flight.rise * real(step + 1);
        let under = (top - TREAD_THICKNESS).max(0.0);

        piece(
          middle_of(step),
          flight.step_angle,
          (inner, outer),
          outer,
          floor + under,
          top - under,
        )
      })
      .collect();
    let well = self
      .stairwells()
      .into_iter()
      .find(|well| matches!(well, Stairwell::Sector { storey, .. } if *storey == flight.storey + 1))
      .unwrap_or(Stairwell::Sector {
        storey: flight.storey + 1,
        from: flight.end(),
        to: flight.end(),
      });
    let hole_from = match well {
      Stairwell::Sector { from, .. } => from,
      Stairwell::Rect { .. } => flight.end(),
    };
    // A rail up the treads' inner ends. Under the hole in the floor above it stands on
    // up through the hole, a rail's height above that floor, and guards the hole's long
    // side.
    let mut guards: Vec<Collider> = (0..flight.steps)
      .map(|step| {
        let top = if middle_of(step) + flight.step_angle / 2.0 > hole_from {
          height + RAIL_HEIGHT
        } else {
          flight.rise * real(step + 1) + RAIL_HEIGHT
        };

        let under = (flight.rise * real(step + 1) - TREAD_THICKNESS).max(0.0);

        piece(
          middle_of(step),
          flight.step_angle,
          (inner - GUARD_HALF, inner + GUARD_HALF),
          inner,
          floor + under,
          top - under,
        )
      })
      .collect();

    // A rail across the end of the hole the flight passes under.
    if let Stairwell::Sector { from, .. } = well {
      guards.push(Collider {
        x: walked * from.sin(),
        z: walked * from.cos(),
        turn: from,
        shape: ColliderShape::Rect {
          half_width: GUARD_HALF,
          half_depth: STAIR_WIDTH / 2.0,
        },
        base: floor + height,
        height: RAIL_HEIGHT,
      });
    }

    let on_ring =
      |angle: f64, up: f64| Vec3::new(walked * angle.sin(), floor + up, walked * angle.cos());
    // The landings are walked round the ring, not straight across it: a few places
    // along each keep the line on the ring.
    let landing = |from: f64, up: f64| {
      (0..LANDING_PLACES)
        .map(move |place| from + flight.landing_angle() * real(place) / real(LANDING_PLACES))
        .map(move |angle| on_ring(angle, up))
    };
    let mut line: Vec<Vec3> = landing(flight.start - flight.landing_angle(), 0.0).collect();

    line
      .extend((0..flight.steps).map(|step| on_ring(middle_of(step), flight.rise * real(step + 1))));
    line.extend(
      landing(flight.end(), height)
        .skip(1)
        .chain([on_ring(flight.end() + flight.landing_angle(), height)]),
    );

    Climb {
      kind: ClimbKind::Spiral,
      from_storey: flight.storey,
      steps: flight.steps,
      rise: flight.rise,
      going: flight.step_angle * walked,
      width: STAIR_WIDTH - GUARD_HALF,
      line,
      treads,
      guards,
      well,
    }
  }
}
