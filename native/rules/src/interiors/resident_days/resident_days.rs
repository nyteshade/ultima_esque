//! How the people of a plan keep their day.

use super::resident_day::ResidentDay;
use crate::frame_step::frame_length;
use crate::interiors::air::Air;
use crate::interiors::furnishing::{Collider, Person, Point};
use crate::interiors::hours::within_hours;
use crate::interiors::room_plan::RoomPlan;
use crate::weather::outlook::DRIVEN_IN;
use world::js_number::{atan2, cos, hypot, max, min, sin};

/// Height at which someone lying in a bed rests, in meters. Same value as `BED_TOP` in
/// resident-days.js.
pub const BED_TOP: f64 = 0.62;

/// How far toward the foot of the bed from its middle a sleeper is laid, in meters.
/// Same value as `BED_FOOT`.
const BED_FOOT: f64 = 0.9;

/// How dark it must be, 0–1, before someone with a bed is in it. Same value as
/// `ABED_ABOVE`.
const ABED_ABOVE: f64 = 0.8;

/// The hour of the day after which rain brings those with a seat to it early. Same
/// value as `SHELTER_AFTER`.
const SHELTER_AFTER: f64 = 8.0;

/// How near a visitor must come for someone to turn and face them, in meters. Same
/// value as `NOTICES_WITHIN`.
const NOTICES_WITHIN: f64 = 4.5;

/// How far to either side someone sitting can turn, in radians. Same value as
/// `SEATED_TURN`.
const SEATED_TURN: f64 = 0.7;

/// How fast someone turns toward what they look at: the share of the way per second.
/// Same value as `TURN_RATE`.
const TURN_RATE: f64 = 3.0;

/// The half width given to the floor someone has left. Same value as `NOT_THERE`.
const NOT_THERE: f64 = -9.0;

/// The people a place's plan puts in it, and how each keeps their day. Mirrors
/// `createResidentDays` in `renderer/interiors/resident-days.js`.
///
/// Each stands or sits where the plan says. They notice company: one turns to face a
/// visitor who comes close and turns back when the visitor moves off. Some are only
/// there for part of the day, and some go to bed at night. Nobody is in the way, or can
/// be spoken to, while they are away or asleep.
#[derive(Debug, Clone, PartialEq)]
pub struct ResidentDays {
  /// Everyone, as they are now.
  residents: Vec<ResidentDay>,
}

impl ResidentDays {
  /// The people of a plan, each where the plan puts them.
  pub fn of(plan: &RoomPlan) -> Self {
    let mut colliders = 0;
    let mut residents = Vec::new();

    for item in &plan.items {
      let collider = item.collider.map(|_| colliders);

      if let Some(person) = item.person {
        residents.push(ResidentDay {
          x: person.x,
          z: person.z,
          trade: person.trade,
          seat: person.seat,
          away: false,
          asleep: false,
          lying: false,
          bed_at: person
            .bed
            .map(|(x, z)| Point::new(x, BED_TOP, z + BED_FOOT)),
          facing: person.turn,
          hw: item.collider.map_or(0.0, |collider| collider.hw),
          home: person.turn,
          hours: person.hours,
          girth: item.collider.map_or(0.0, |collider| collider.hw),
          collider,
        });
      }

      if item.collider.is_some() {
        colliders += 1;
      }
    }

    Self { residents }
  }

  /// The people `plans` names, each with the half width of floor they take up, as
  /// `createResidentDays` in resident-days.js takes its `ResidentPlan`s: for people who
  /// are not put in a place by one of the browser's plans (the native buildings mark
  /// their beds and posts instead). None of them has a collider of a plan's.
  pub fn of_people(plans: &[(Person, f64)]) -> Self {
    Self {
      residents: plans
        .iter()
        .map(|&(person, girth)| ResidentDay {
          x: person.x,
          z: person.z,
          trade: person.trade,
          seat: person.seat,
          away: false,
          asleep: false,
          lying: false,
          bed_at: person
            .bed
            .map(|(x, z)| Point::new(x, BED_TOP, z + BED_FOOT)),
          facing: person.turn,
          hw: girth,
          home: person.turn,
          hours: person.hours,
          girth,
          collider: None,
        })
        .collect(),
    }
  }

  /// Everyone, as they are now, in the plan's order.
  pub fn residents(&self) -> &[ResidentDay] {
    &self.residents
  }

  /// Where the people who can be spoken to are, as `(x, z, post)` with the place in
  /// meters: everyone who is neither away nor asleep.
  pub fn awake(&self) -> Vec<(f64, f64, Option<&'static str>)> {
    self
      .residents
      .iter()
      .filter(|resident| !resident.asleep && !resident.away)
      .map(|resident| (resident.x, resident.z, resident.trade))
      .collect()
  }

  /// Takes whoever is away or abed out of the way, and puts back whoever has returned:
  /// `colliders` are the plan's (`RoomPlan::colliders`), and each person's own is given
  /// the half width they block now.
  pub fn clear_the_floor(&self, colliders: &mut [Collider]) {
    for resident in &self.residents {
      if let Some(collider) = resident.collider.and_then(|index| colliders.get_mut(index)) {
        collider.hw = resident.hw;
      }
    }
  }

  /// Lets a frame that lasted `lasted` seconds pass, taken as [`frame_length`] takes
  /// it, under a sky, with the visitor at `(x, z)` in meters.
  pub fn update(&mut self, lasted: f64, air: &Air, visitor: (f64, f64)) {
    let dt = frame_length(lasted);
    let night = 1.0 - air.day;

    for resident in &mut self.residents {
      let abed = resident.bed_at.is_some() && night > ABED_ABOVE;
      // Some people are only here for part of the day. Rain brings those with a seat to
      // come to in early: nobody waits for evening to get out of the wet.
      let sheltering = resident.seat.is_some() && air.fall > DRIVEN_IN && air.hour > SHELTER_AFTER;

      resident.away = !within_hours(air.hour, resident.hours) && !sheltering;
      resident.hw = if !resident.away && !abed {
        resident.girth
      } else {
        NOT_THERE
      };

      if resident.away {
        continue;
      }

      // After dark, someone with a bed is in it, and not to be disturbed.
      resident.asleep = abed;
      resident.lying = abed;

      if abed {
        resident.facing = 0.0;

        continue;
      }

      let home = resident.home;
      let near = hypot(visitor.0 - resident.x, visitor.1 - resident.z) < NOTICES_WITHIN;
      let toward = if near {
        atan2(visitor.0 - resident.x, visitor.1 - resident.z)
      } else {
        home
      };
      let aside = atan2(sin(toward - home), cos(toward - home));
      // Someone sitting only turns as far as the seat allows.
      let wanted = home
        + if resident.seat.is_some() {
          max(-SEATED_TURN, min(SEATED_TURN, aside))
        } else {
          aside
        };
      let now = resident.facing;
      let turn = atan2(sin(wanted - now), cos(wanted - now));

      resident.facing = now + turn * min(1.0, dt * TURN_RATE);
    }
  }
}
