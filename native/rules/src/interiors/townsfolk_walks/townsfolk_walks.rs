//! Who the townsfolk are and where each walks.

use super::townsperson::Townsperson;
use crate::frame_step::frame_length;
use crate::interiors::furnishing::Palette;
use crate::interiors::pick::{count, pick};
use world::js_number::{atan2, hypot, max, round, sign, to_uint32};
use world::rng::Mulberry32;

/// Colours townsfolk wear: tunics, hose and cloaks are all drawn from these. Same values
/// as `TUNICS` in townsfolk-walks.js.
pub const TUNICS: [&str; 7] = [
  "#7a4a3a", "#4a6a4a", "#8a7a4a", "#5a4a7a", "#8a5a2e", "#3f5f7a", "#6a6a6a",
];

/// Colours of their hair. Same values as `HAIR`.
pub const HAIR: [&str; 5] = ["#2a2018", "#4a3324", "#7a5a34", "#b08a4a", "#8a8a8a"];

/// Colours of their skin. Same values as `SKIN`.
pub const SKIN: [&str; 5] = ["#d9a07a", "#c68a62", "#a8704a", "#e6b894", "#8a5a3c"];

/// What they wear on their heads; the empty ones go bareheaded. Same values as `HATS`.
const HATS: [&str; 6] = ["hood", "straw", "cap", "", "", ""];

/// What the number of townsfolk and half the place's width are multiplied by to seed
/// the draw. Same values as in `createTownsfolkWalks`.
const SEED_PER_PERSON: f64 = 977.0;
/// See [`SEED_PER_PERSON`].
const SEED_PER_METER: f64 = 13.0;

/// The share of townsfolk who wear a skirt. Same value as `SKIRTED`.
const SKIRTED: f64 = 0.45;

/// The slightest build and how much stouter the stoutest is; the shortest and how much
/// taller the tallest is. Same values as in `createTownsfolkWalks`.
const GIRTH_LEAST: f64 = 0.88;
/// See [`GIRTH_LEAST`].
const GIRTH_RANGE: f64 = 0.32;
/// See [`GIRTH_LEAST`].
const HEIGHT_LEAST: f64 = 0.86;
/// See [`GIRTH_LEAST`].
const HEIGHT_RANGE: f64 = 0.2;

/// The longest anyone waits before first setting off, in seconds; the slowest pace and
/// how much faster the fastest is, in meters per second; and the shortest wait at the
/// end of a walk with how much longer the longest is, in seconds. Same values as in
/// `createTownsfolkWalks`.
const FIRST_WAIT: f64 = 6.0;
/// See [`FIRST_WAIT`].
const PACE_LEAST: f64 = 1.1;
/// See [`FIRST_WAIT`].
const PACE_RANGE: f64 = 0.5;
/// See [`FIRST_WAIT`].
const WAIT_LEAST: f64 = 2.0;
/// See [`FIRST_WAIT`].
const WAIT_RANGE: f64 = 8.0;

/// The share of walks that end near a door or a stall. Same value as `TO_A_HAUNT`.
const TO_A_HAUNT: f64 = 0.62;

/// How far from a haunt a walk to it may end, across, in meters. Same value as
/// `HAUNT_SPREAD`.
const HAUNT_SPREAD: f64 = 2.2;

/// How far inside the walls a walk to a haunt must end, in meters. Same value as
/// `HAUNT_MARGIN`.
const HAUNT_MARGIN: f64 = 3.0;

/// How far inside the walls a walk to nowhere in particular ends, in meters. Same value
/// as `WANDER_MARGIN`.
const WANDER_MARGIN: f64 = 4.0;

/// How many places a person thinks of before giving up. Same value as `TRIES`.
const TRIES: u32 = 30;

/// How far inside the gate wall the place of last resort is, in meters. Same value as
/// `BY_THE_GATE`.
const BY_THE_GATE: f64 = 8.0;

/// One person in this many keeps late hours, and carries a lantern. Same value as
/// `LATE_ONE_IN`.
const LATE_ONE_IN: usize = 4;

/// How much daylight, 0–1, brings everyone else out of doors. Same value as `OUT_ABOVE`.
const OUT_ABOVE: f64 = 0.35;

/// A lantern is lit while there is less daylight than this, 0–1. Same value as
/// `LANTERN_BELOW`.
const LANTERN_BELOW: f64 = 0.4;

/// How near a visitor must come for a person to stop and face them, in meters. Same
/// value as `MEETS_WITHIN`.
const MEETS_WITHIN: f64 = 2.1;

/// How long, at least, someone who has been walked up to stays put, in seconds. Same
/// value as `MEETING_PAUSE`.
const MEETING_PAUSE: f64 = 0.6;

/// How near its end a walk counts as finished, in meters. Same value as
/// `ARRIVED_WITHIN`.
const ARRIVED_WITHIN: f64 = 0.4;

/// How long, in seconds, a person goes round something before going somewhere else.
/// Same value as `STUCK_FOR`.
const STUCK_FOR: f64 = 5.0;

/// The townsfolk of an open-air place: who they are and where each one walks. Mirrors
/// `createTownsfolkWalks` in `renderer/interiors/townsfolk-walks.js`.
///
/// Each one picks somewhere to go, walks straight there, waits a while and picks again.
/// If something is in the way they go round it, and give up and choose somewhere else if
/// that takes too long. Most go indoors after dark, so the streets empty at night.
#[derive(Debug, Clone, PartialEq)]
pub struct TownsfolkWalks {
  /// The draw that decided who they are and goes on deciding where they go.
  rng: Mulberry32,
  /// Half the place's width, in meters.
  half_w: f64,
  /// Half the place's depth, in meters.
  half_d: f64,
  /// Places people have reason to go, as `(x, z)` in meters.
  haunts: Vec<(f64, f64)>,
  /// Everyone, as they are now.
  people: Vec<Townsperson>,
}

impl TownsfolkWalks {
  /// Peoples a place `half_w` by `half_d` meters from its middle with `count`
  /// townsfolk. `haunts` are the places they have reason to go (doors and market
  /// stalls), and `blocked` is true where nobody can stand.
  pub fn new(
    count_of_people: u32,
    half_w: f64,
    half_d: f64,
    haunts: Vec<(f64, f64)>,
    blocked: impl Fn(f64, f64) -> bool,
  ) -> Self {
    let seed = f64::from(count_of_people) * SEED_PER_PERSON + round(half_w * SEED_PER_METER);
    let mut folk = Self {
      rng: Mulberry32::new(to_uint32(seed)),
      half_w,
      half_d,
      haunts,
      people: Vec::new(),
    };

    for _ in 0..count_of_people {
      let look = Palette {
        tunic: Some(pick(&mut folk.rng, &TUNICS)),
        hose: Some(pick(&mut folk.rng, &TUNICS)),
        hair: Some(pick(&mut folk.rng, &HAIR)),
        skin: Some(pick(&mut folk.rng, &SKIN)),
        cloak: Some(pick(&mut folk.rng, &TUNICS)),
        skirt: Some(folk.rng.next_f64() < SKIRTED),
        hat: Some(pick(&mut folk.rng, &HATS)).filter(|hat| !hat.is_empty()),
        girth: Some(GIRTH_LEAST + GIRTH_RANGE * folk.rng.next_f64()),
        height: Some(HEIGHT_LEAST + HEIGHT_RANGE * folk.rng.next_f64()),
      };
      let at = folk.somewhere(&blocked);
      // One in four keeps late hours, and carries a lantern to see by.
      let lantern = folk.people.len().is_multiple_of(LATE_ONE_IN);
      let goal = folk.somewhere(&blocked);
      let wait = folk.rng.next_f64() * FIRST_WAIT;
      let pace = PACE_LEAST + PACE_RANGE * folk.rng.next_f64();

      folk.people.push(Townsperson {
        look,
        lantern,
        at,
        goal,
        wait,
        pace,
        stuck: 0.0,
        turn: 0.0,
        out: true,
        lit: lantern,
        speed: 0.0,
      });
    }

    folk
  }

  /// Everyone, as they are now.
  pub fn people(&self) -> &[Townsperson] {
    &self.people
  }

  /// Where everyone out in the streets right now is, as `(x, z)` in meters.
  pub fn abroad(&self) -> Vec<(f64, f64)> {
    self
      .people
      .iter()
      .filter(|person| person.out)
      .map(|person| person.at)
      .collect()
  }

  /// Thinks of somewhere to go: more often than not somewhere in particular, a door or
  /// what a stall is selling.
  fn somewhere(&mut self, blocked: &impl Fn(f64, f64) -> bool) -> (f64, f64) {
    if !self.haunts.is_empty() && self.rng.next_f64() < TO_A_HAUNT {
      let chosen = (self.rng.next_f64() * count(self.haunts.len())).floor();
      let haunt = world::js_number::element(&self.haunts, chosen).unwrap_or((0.0, 0.0));
      let x = haunt.0 + (self.rng.next_f64() - 0.5) * HAUNT_SPREAD;
      let z = haunt.1 + (self.rng.next_f64() - 0.5) * HAUNT_SPREAD;

      if !blocked(x, z)
        && x.abs() < self.half_w - HAUNT_MARGIN
        && z.abs() < self.half_d - HAUNT_MARGIN
      {
        return (x, z);
      }
    }

    for _ in 0..TRIES {
      let x = (self.rng.next_f64() * 2.0 - 1.0) * (self.half_w - WANDER_MARGIN);
      let z = (self.rng.next_f64() * 2.0 - 1.0) * (self.half_d - WANDER_MARGIN);

      if !blocked(x, z) {
        return (x, z);
      }
    }

    (0.0, self.half_d - BY_THE_GATE)
  }

  /// Lets a frame that lasted `lasted` seconds pass, taken as [`frame_length`] takes
  /// it. `day` is how much daylight there is, 0–1,
  /// `visitor` where the avatar is, as `(x, z)` in meters, and `blocked` is true where
  /// nobody can stand.
  pub fn update(
    &mut self,
    lasted: f64,
    day: f64,
    visitor: (f64, f64),
    blocked: impl Fn(f64, f64) -> bool,
  ) {
    let dt = frame_length(lasted);

    for index in 0..self.people.len() {
      let Some(mut person) = self.people.get(index).cloned() else {
        continue;
      };
      let dx = person.goal.0 - person.at.0;
      let dz = person.goal.1 - person.at.1;
      let far = hypot(dx, dz);

      person.out = day > OUT_ABOVE || index % LATE_ONE_IN == 0;
      person.lit = person.lantern && day < LANTERN_BELOW;
      person.speed = 0.0;

      if person.out {
        // Someone the visitor walks up to stops and turns to face them.
        let met = hypot(visitor.0 - person.at.0, visitor.1 - person.at.1) < MEETS_WITHIN;

        if met {
          person.wait = max(person.wait, MEETING_PAUSE);
          person.turn = atan2(visitor.0 - person.at.0, visitor.1 - person.at.1);
        }

        if person.wait > 0.0 {
          person.wait -= dt;
        } else if far < ARRIVED_WITHIN {
          person.goal = self.somewhere(&blocked);
          person.wait = WAIT_LEAST + self.rng.next_f64() * WAIT_RANGE;
        } else {
          self.walk(&mut person, dt, (dx, dz, far), &blocked);
        }
      }

      if let Some(kept) = self.people.get_mut(index) {
        *kept = person;
      }
    }
  }

  /// Takes one person a frame's stride toward their goal, `toward` being the way there
  /// as `(dx, dz, distance)`. Something in the way is walked round: along whichever side
  /// of it is open, for a few seconds at most before thinking of somewhere else to go.
  fn walk(
    &mut self,
    person: &mut Townsperson,
    dt: f64,
    toward: (f64, f64, f64),
    blocked: &impl Fn(f64, f64) -> bool,
  ) {
    let (dx, dz, far) = toward;
    let stride = person.pace * dt;
    // `Math.sign(dx || 1)`: a step of nothing, or of no number, counts as forward.
    let or_one = |step: f64| {
      if step == 0.0 || step.is_nan() {
        1.0
      } else {
        step
      }
    };
    let ways = [
      (
        person.at.0 + dx / far * stride,
        person.at.1 + dz / far * stride,
      ),
      (person.at.0 + sign(or_one(dx)) * stride, person.at.1),
      (person.at.0, person.at.1 + sign(or_one(dz)) * stride),
    ];
    let way = ways.iter().position(|(x, z)| !blocked(*x, *z));

    person.stuck = if way == Some(0) {
      0.0
    } else {
      person.stuck + dt
    };

    match way.and_then(|open| ways.get(open)) {
      Some(open) if person.stuck <= STUCK_FOR || person.stuck.is_nan() => {
        person.turn = atan2(open.0 - person.at.0, open.1 - person.at.1);
        person.at = *open;
        person.speed = person.pace;
      }
      _ => {
        person.goal = self.somewhere(blocked);
        person.stuck = 0.0;
      }
    }
  }
}
