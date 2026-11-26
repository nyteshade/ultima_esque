//! Growing a tree's skeleton: trunk, boughs, branches and twigs.

use std::f64::consts::TAU;

use world::rng::Mulberry32;

use crate::math::Vec3;
use crate::number::real;

use super::chance::{GOLDEN_ANGLE, any_bearing, between, spoke};
use super::habit::Habit;
use super::limb::Limb;

/// How many spans the trunk is drawn in: enough for its lean and its foot's flare to
/// read as curves.
const TRUNK_SPANS: usize = 10;

/// How much thinner the trunk is at the first fork than at breast height, as a share:
/// an open-grown trunk keeps about three quarters of its girth up to its boughs.
const TRUNK_TAPER: f64 = 0.75;

/// A side branch's radius as a share of its parent's where it leaves. Leonardo's rule:
/// the cross-sections of the limbs after a fork add up to the one before it. A side
/// branch of 0.62 leaves the parent 0.78 of its radius (0.62² + 0.78² = 1).
const SIDE_SHARE: f64 = 0.62;

/// A side branch's length as a share of its parent's. Measured trees give 0.6 to 0.8
/// from one order to the next; 0.62 keeps three orders inside the crown.
const LENGTH_SHARE: f64 = 0.62;

/// How much shorter a side branch near its parent's tip is than one near its foot: the
/// length share falls by this much along the parent.
const TIPWARD_SHORTENING: f64 = 0.5;

/// How much the length, the angle and the bearing of a branch vary from one to the
/// next, as a share either way.
const VARIETY: f64 = 0.2;

/// How much a limb thins along each span apart from what its side branches take, as a
/// share kept.
const SPAN_TAPER: f64 = 0.94;

/// How long the shoot that carries on from a limb's tip is, as a share of a side
/// branch's length: shorter, since the limb has already grown its length.
const LEADER_SHARE: f64 = 0.7;

/// A tree's skeleton: every limb, and where its crown is.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Skeleton {
  /// Every limb, trunk first.
  pub(super) limbs: Vec<Limb>,
  /// The middle of the crown.
  pub(super) crown_center: Vec3,
}

/// What one limb is grown from.
struct Shoot {
  /// Where it leaves its parent.
  from: Vec3,
  /// The way it sets out, one metre long.
  heading: Vec3,
  /// How long it grows, in metres.
  length: f64,
  /// Its radius at its foot, in metres.
  radius: f64,
  /// How many forks it is from the trunk.
  order: u32,
}

/// Grows the skeleton of a tree of the given habit. The same generator state gives the
/// same tree.
pub(super) fn grow(habit: &Habit, rng: &mut Mulberry32) -> Skeleton {
  let trunk_height = habit.height * habit.trunk_share;
  let lean = any_bearing(rng) * (habit.lean * trunk_height);
  let trunk: Vec<(Vec3, f64)> = (0..=TRUNK_SPANS)
    .map(|span| {
      let share = real(span) / real(TRUNK_SPANS);

      (
        lean * (share * share) + Vec3::Y * (trunk_height * share),
        habit.trunk_radius * (1.0 - (1.0 - TRUNK_TAPER) * share),
      )
    })
    .collect();
  let fork = lean + Vec3::Y * trunk_height;
  let crown_height = habit.height - trunk_height;
  let mut skeleton = Skeleton {
    limbs: vec![Limb {
      path: trunk,
      order: 0,
    }],
    crown_center: fork + Vec3::Y * (crown_height / 2.0),
  };
  // Leonardo's rule shares the trunk's cross-section among the boughs.
  let bough_radius = habit.trunk_radius * TRUNK_TAPER / real(habit.boughs.max(1)).sqrt();
  let turn = between(rng, 0.0, GOLDEN_ANGLE);

  for bough in 0..habit.boughs {
    // The first bough carries on nearly upright; the rest lean out all round.
    let spread = if bough == 0 {
      habit.spread_degrees * VARIETY
    } else {
      habit.spread_degrees * between(rng, 1.0 - VARIETY, 1.0 + VARIETY)
    }
    .to_radians();
    let out = spoke(Vec3::Y, turn + GOLDEN_ANGLE * real(bough));
    let heading = Vec3::Y * spread.cos() + out * spread.sin();
    // Long enough to reach the edge of the crown the way the bough is heading.
    let reach = (crown_height * spread.cos()).hypot(habit.crown_radius * spread.sin());

    let length = reach * between(rng, 1.0 - VARIETY, 1.0);

    branch(
      &mut skeleton,
      habit,
      rng,
      &Shoot {
        from: fork,
        heading,
        length,
        radius: bough_radius,
        order: 1,
      },
    );
  }

  skeleton
}

/// Grows one limb and everything that branches from it.
fn branch(skeleton: &mut Skeleton, habit: &Habit, rng: &mut Mulberry32, shoot: &Shoot) {
  let last = shoot.order >= habit.orders;
  let spans = habit.forks + 1;
  let step = shoot.length / real(spans);
  let ceiling = habit.height * habit.ceiling;
  let floor = habit.height * habit.floor;
  let around = between(rng, 0.0, GOLDEN_ANGLE);
  let (mut at, mut heading, mut radius) = (shoot.from, shoot.heading, shoot.radius);
  let mut path = vec![(at, radius)];
  let mut shoots = Vec::new();

  for span in 1..=spans {
    let astray = spoke(heading, between(rng, 0.0, TAU)) * habit.wander;

    heading = (heading + Vec3::Y * habit.lift + astray).unit_or(Vec3::Y);
    at = at + heading * step;

    if at.y > ceiling || at.y < floor {
      // A flat-topped tree turns its growth level where it meets its ceiling, and a
      // parasol's underside is as level as its top.
      at.y = at.y.clamp(floor.min(ceiling), ceiling);
      heading = Vec3::new(heading.x, 0.0, heading.z).unit_or(heading);
    }

    radius *= SPAN_TAPER;

    if span < spans && !last {
      let share = real(span) / real(spans);
      let angle = habit.fork_degrees.to_radians() * between(rng, 1.0 - VARIETY, 1.0 + VARIETY);
      let side = spoke(heading, around + GOLDEN_ANGLE * real(span));

      shoots.push(Shoot {
        from: at,
        heading: (heading * angle.cos() + side * angle.sin()).unit_or(heading),
        length: shoot.length
          * LENGTH_SHARE
          * (1.0 + TIPWARD_SHORTENING * (0.5 - share))
          * between(rng, 1.0 - VARIETY, 1.0 + VARIETY),
        radius: radius * SIDE_SHARE,
        order: shoot.order + 1,
      });
      // What the side branch takes, the parent loses (Leonardo's rule).
      radius *= (1.0 - SIDE_SHARE * SIDE_SHARE).sqrt();
    }

    path.push((at, if span == spans && last { 0.0 } else { radius }));
  }

  if !last {
    // The limb's own tip grows on as a branch of the next order.
    shoots.push(Shoot {
      from: at,
      heading,
      length: shoot.length * LENGTH_SHARE * LEADER_SHARE,
      radius,
      order: shoot.order + 1,
    });
  }

  skeleton.limbs.push(Limb {
    path,
    order: shoot.order,
  });

  for shoot in &shoots {
    branch(skeleton, habit, rng, shoot);
  }
}
