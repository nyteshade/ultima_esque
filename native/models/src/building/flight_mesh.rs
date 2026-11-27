//! A straight flight as joinery: strings, treads, risers, newels and a balustrade; and a
//! loft ladder of stiles and flat rungs.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::number::{real, whole};
use crate::shape::{Shape, cuboid};

use super::building_plan::BuildingPlan;
use super::lay::{Grained, loft};
use super::partition::{Axis, PARTITION_THICKNESS};
use super::stair::{Flight, LADDER_RISE, STAIR_WIDTH};
use super::wall_side::WallSide;

/// Thickness of a string, the sloping board each end of a tread is housed in, in
/// metres: a 2-inch plank.
const STRING: f64 = 0.05;

/// How far a string reaches below the line of the treads' back edges, in metres, square
/// to the floor: enough to house the tread and riser with 2 inches to spare.
const STRING_BELOW: f64 = 0.12;

/// How far a string stands above the line of the nosings, in metres.
const STRING_ABOVE: f64 = 0.05;

/// Thickness of a tread, in metres: inch-and-a-half oak.
const TREAD: f64 = 0.04;

/// How far a tread's nosing oversails the riser below, in metres.
const NOSING: f64 = 0.02;

/// Thickness of a riser board, in metres.
const RISER: f64 = 0.02;

/// Side of a newel post, in metres: 4 inches.
pub(super) const NEWEL: f64 = 0.1;

/// Height of a handrail above the nosings and above a landing, in metres: 0.9, where a
/// hand falls for someone 1.75 m tall.
pub(super) const RAIL_HEIGHT: f64 = 0.9;

/// Width and depth of a handrail, in metres: a section a hand closes round.
const RAIL: (f64, f64) = (0.06, 0.05);

/// Side of a square baluster, in metres.
const BALUSTER: f64 = 0.03;

/// The widest gap between balusters round a stair's hole, in metres: under a child's
/// head, the rule every guard rail is still built to.
const BALUSTER_GAP: f64 = 0.12;

/// How near a wall the edge of a flight may be and still count as against it, in
/// metres: the side of a flight against a wall needs no balustrade.
const AGAINST_WALL: f64 = 0.1;

/// Width and thickness of a ladder's stile, in metres: a 4-by-2.
const STILE: (f64, f64) = (0.1, 0.045);

/// Depth and thickness of a ladder's flat rung, in metres: a foot's ball rests on it.
const RUNG: (f64, f64) = (0.14, 0.03);

/// The frame a flight is built in: its foot, the way it climbs and the way across it.
struct FlightFrame {
  /// The middle of the foot, on the floor.
  foot: Vec3,
  /// The way it climbs, one metre long.
  on: Vec3,
  /// The way across it, one metre long.
  across: Vec3,
}

impl FlightFrame {
  /// The place `along` the flight's run, `up` from its floor and `aside` from its middle.
  fn at(&self, along: f64, up: f64, aside: f64) -> Vec3 {
    self.foot + self.on * along + Vec3::Y * up + self.across * aside
  }

  /// A box between two opposite corners given as (along, up, aside).
  fn boxed(&self, from: (f64, f64, f64), to: (f64, f64, f64)) -> Shape {
    let (a, b) = (self.at(from.0, from.1, from.2), self.at(to.0, to.1, to.2));

    cuboid(
      Vec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)),
      Vec3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)),
    )
  }

  /// A board standing on edge along the flight: the flat `outline` of (along, up)
  /// points, from `aside.0` to `aside.1` across.
  fn board(&self, outline: &[(f64, f64)], aside: (f64, f64)) -> Shape {
    let ring = |at: f64| -> Vec<Vec3> {
      outline
        .iter()
        .map(|&(along, up)| self.at(along, up, at))
        .collect()
    };

    loft(&[ring(aside.0), ring(aside.1)], outline, outline)
  }
}

impl BuildingPlan {
  /// One straight flight or ladder as a closed mesh.
  pub(super) fn flight_mesh(&self, flight: &Flight, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let height = self.storeys.get(flight.from_storey).copied().unwrap_or(0.0);
    let steps = if flight.ladder {
      whole((height / LADDER_RISE).ceil()).max(1)
    } else {
      self.steps_of(flight.from_storey).0
    };
    let (rise, going, run) = (height / real(steps), flight.run / real(steps), flight.run);
    let along_x = matches!(flight.toward, WallSide::South | WallSide::North);
    let frame = FlightFrame {
      foot: Vec3::new(
        flight.foot_x,
        self.floor_level(flight.from_storey),
        flight.foot_z,
      ),
      on: flight.toward.outward(),
      across: if along_x { Vec3::X } else { Vec3::Z },
    };
    let half = STAIR_WIDTH / 2.0;
    let slope = height / run;
    // A string between the line under the treads and the line over the nosings, cut
    // level at the floor below and plumb at the floor above.
    let (below, above) = if flight.ladder {
      (STILE.0 / 2.0, STILE.0 / 2.0)
    } else {
      (STRING_BELOW, rise + STRING_ABOVE)
    };
    let string = [
      (0.0, 0.0),
      (below / slope, 0.0),
      (run, height - below),
      (run, height),
      ((height - above) / slope, height),
      (0.0, above),
    ];
    let thick = if flight.ladder { STILE.1 } else { STRING };

    if !detail.shows(TREAD) {
      // From far off a flight is its wedge.
      let wedge = [(0.0, 0.0), (run, 0.0), (run, height)];

      mesh.add(
        &frame.board(&wedge, (-half, half)),
        &made.boards.along(frame.on * run + Vec3::Y * height),
        Shading::Flat,
      );

      return mesh;
    }

    for side in [-1.0, 1.0] {
      let (inner, outer) = (side * (half - thick), side * half);

      mesh.add(
        &frame.board(&string, (inner.min(outer), inner.max(outer))),
        &made.timber.along(frame.on * run + Vec3::Y * height),
        Shading::Flat,
      );
    }

    let (depth, thickness) = if flight.ladder {
      RUNG
    } else {
      (going + NOSING, TREAD)
    };

    for step in 1..=steps {
      let (front, top) = (going * real(step - 1), rise * real(step));
      let tread = frame.boxed(
        (front - NOSING, top - thickness, -half + thick),
        (front - NOSING + depth, top, half - thick),
      );

      mesh.add(&tread, &made.boards.along(frame.across), Shading::Flat);

      if !flight.ladder {
        let riser = frame.boxed(
          (front, top - rise, -half + thick),
          (front + RISER, top - thickness, half - thick),
        );

        mesh.add(
          &riser,
          &made.boards.toned(RISER_TONE).along(frame.across),
          Shading::Flat,
        );
      }
    }

    if detail.shows(BALUSTER) {
      self.balustrade(flight, &frame, (rise, going, height), &mut mesh);
    }

    mesh
  }

  /// True when one side of a flight (`side` -1 or 1 across it) stands clear of the
  /// walls of the storey it climbs from, so that the flight needs a handrail there:
  /// see [`BuildingPlan::side_is_open`].
  pub(super) fn flight_side_is_open(&self, flight: &Flight, side: f64) -> bool {
    self.side_is_open(flight, side, flight.from_storey)
  }

  /// True when one side of the hole a flight comes up through stands clear of the walls
  /// of the storey above, so that the hole needs a guard there: the spine wall of a
  /// dog-leg walls the flight below and leaves the hole open above.
  pub(super) fn hole_side_is_open(&self, flight: &Flight, side: f64) -> bool {
    self.side_is_open(flight, side, flight.from_storey + 1)
  }

  /// True when the line one side of a flight runs along (`side` -1 or 1 across it) is
  /// farther than [`AGAINST_WALL`] from every outside wall of `storey`, and from the
  /// face of every inside wall of `storey` that runs beside it the whole length of the
  /// flight.
  fn side_is_open(&self, flight: &Flight, side: f64, storey: usize) -> bool {
    let (west, east, north, south) =
      self.interior(storey.min(self.storeys.len().saturating_sub(1)));
    let along_x = matches!(flight.toward, WallSide::South | WallSide::North);
    let across = if along_x { Vec3::X } else { Vec3::Z };
    let foot = Vec3::new(flight.foot_x, 0.0, flight.foot_z);
    let edge = foot + across * (side * STAIR_WIDTH / 2.0);
    let against = (edge.x - west)
      .min(east - edge.x)
      .min(edge.z - north)
      .min(south - edge.z);
    // Where the flight starts and ends along its run, and where its edge is across it,
    // in the coordinates an inside wall beside it is set out in.
    let head = foot + flight.toward.outward() * flight.run;
    let (start, end, aside, axis) = if along_x {
      (foot.z, head.z, edge.x, Axis::AlongZ)
    } else {
      (foot.x, head.x, edge.z, Axis::AlongX)
    };
    let walled = self.partitions.iter().any(|wall| {
      wall.storey == storey
        && wall.axis == axis
        && (wall.at - aside).abs() <= PARTITION_THICKNESS / 2.0 + AGAINST_WALL
        && wall.from.min(wall.to) <= start.min(end) + AGAINST_WALL
        && wall.from.max(wall.to) >= start.max(end) - AGAINST_WALL
    });

    against >= AGAINST_WALL && !walled
  }

  /// The rails that keep people from falling: a handrail up the open side of a stair,
  /// and a guard round the hole in the floor above, on every side not against a wall
  /// except the end the flight arrives at.
  fn balustrade(
    &self,
    flight: &Flight,
    frame: &FlightFrame,
    sizes: (f64, f64, f64),
    mesh: &mut Mesh,
  ) {
    let (rise, going, height) = sizes;
    let (run, half) = (flight.run, STAIR_WIDTH / 2.0);
    let mut rails = Shape::new();
    // A square post at a place, between two heights.
    let mut post = |along: f64, aside: f64, up: (f64, f64), side: f64| {
      rails.merge(&frame.boxed(
        (along - side / 2.0, up.0, aside - side / 2.0),
        (along + side / 2.0, up.1, aside + side / 2.0),
      ));
    };
    let aside = half - NEWEL / 2.0;
    let top = height + RAIL_HEIGHT;
    // The rails, each grained the way it runs; the posts above are all upright.
    let mut level = Grained::new();

    for side in [-1.0, 1.0] {
      let flight_open = self.flight_side_is_open(flight, side);
      // Over a wall that closes the flight's side below, the hole's guard stands on the
      // floor just outside the hole, where the wall carries it.
      let at = side
        * if flight_open {
          aside
        } else {
          half + NEWEL / 2.0
        };

      if self.hole_side_is_open(flight, side) {
        let count = whole(run / BALUSTER_GAP);

        // The guard along the hole's side, level with the floor above.
        post(NEWEL / 2.0, at, (height, top), NEWEL);
        post(run - NEWEL / 2.0, at, (height, top), NEWEL);
        level.put(
          &frame.boxed(
            (0.0, top - RAIL.1, at - RAIL.0 / 2.0),
            (run, top, at + RAIL.0 / 2.0),
          ),
          frame.on,
        );

        for baluster in 1..count {
          let along = run * real(baluster) / real(count);

          post(along, at, (height, top - RAIL.1), BALUSTER);
        }
      }

      if !flight.ladder && flight_open {
        // The handrail up the flight, a newel at its foot and a baluster on each tread.
        let rail = [
          (0.0, rise + RAIL_HEIGHT),
          (run, height + RAIL_HEIGHT),
          (run, height + RAIL_HEIGHT + RAIL.1),
          (0.0, rise + RAIL_HEIGHT + RAIL.1),
        ];

        post(NEWEL / 2.0, at, (0.0, rise + RAIL_HEIGHT + RAIL.1), NEWEL);
        level.put(
          &frame.board(&rail, (at - RAIL.0 / 2.0, at + RAIL.0 / 2.0)),
          frame.on * run + Vec3::Y * height,
        );

        for step in 1..whole(run / going + 0.5) {
          let along = going * (real(step) - 0.5);
          let under = rise + RAIL_HEIGHT + height / run * along;

          post(along, at, (rise * real(step), under), BALUSTER);
        }
      }
    }

    // The guard across the end of the hole over the flight's foot.
    let count = whole(aside * 2.0 / BALUSTER_GAP);

    post(NEWEL / 2.0, -aside, (height, top), NEWEL);
    post(NEWEL / 2.0, aside, (height, top), NEWEL);
    level.put(
      &frame.boxed(
        (NEWEL / 2.0 - RAIL.0 / 2.0, top - RAIL.1, -aside),
        (NEWEL / 2.0 + RAIL.0 / 2.0, top, aside),
      ),
      frame.across,
    );

    for baluster in 1..count {
      let at = -aside + aside * 2.0 * real(baluster) / real(count);

      post(NEWEL / 2.0, at, (height, top - RAIL.1), BALUSTER);
    }

    mesh.add(&rails, &self.materials.timber.along(Vec3::Y), Shading::Flat);
    level.paint(mesh, &self.materials.timber, Shading::Flat);
  }
}

/// How much darker a riser is than a tread: it faces down the stair, away from the
/// windows, and is never scrubbed.
const RISER_TONE: f64 = 0.85;
