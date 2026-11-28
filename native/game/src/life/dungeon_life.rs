//! A dungeon level and the small things that live in its dark: bats circling under the
//! roof of each chamber and rats scurrying along the floor (`rules::interiors::dungeon::
//! VerminRun`, the port of vermin-run.js).

use std::sync::Arc;

use models::{DungeonLevel, LifeKind};
use render::{BoneTurn, Living, LivingPose};
use rules::interiors::dungeon::{LevelPlan, VerminRun};
use rules::interiors::furnishing::ItemLight;

/// A dye of no colour of its own: vermin keep their own colours.
const UNDYED: [f64; 4] = [1.0, 1.0, 1.0, 0.0];

/// One dungeon level as it stands somewhere on the map, with its vermin.
#[derive(Debug, Clone)]
pub struct DungeonLife {
  /// The level: its layout, its rock and what lies about. The land keeps it once laid
  /// out (`land/dungeon_levels.rs`), so asking for a level again reads this rather
  /// than laying it out again.
  level: Arc<DungeonLevel>,
  /// The plan the level was laid out from: its torches, its chambers and its seed for
  /// the vermin. Kept with the level, and never changed.
  plan: Arc<LevelPlan>,
  /// Its bats and rats. These move while the avatar is down, so each entry makes its
  /// own from the plan's dens and seed.
  vermin: VerminRun,
  /// Where the middle of its floor is, in metres east, up and south.
  origin: [f64; 3],
}

impl DungeonLife {
  /// The life of a level laid out already: `plan` and `level` are what the land keeps
  /// (they never change), and only the vermin are made here, cheaply, the same way every
  /// time: `VerminRun::new` seeds from the plan alone. `origin` is where the middle of
  /// the level's floor lies under the mouth asked for.
  #[must_use]
  pub fn of(plan: Arc<LevelPlan>, level: Arc<DungeonLevel>, origin: [f64; 3]) -> Self {
    Self {
      level,
      vermin: VerminRun::new(&plan.dens, plan.vermin_seed),
      plan,
      origin,
    }
  }

  /// The level.
  #[must_use]
  pub fn level(&self) -> &DungeonLevel {
    &self.level
  }

  /// Its torches and glowing growths, in metres from the middle of its floor.
  #[must_use]
  pub fn lights(&self) -> &[ItemLight] {
    &self.plan.lights
  }

  /// Where the middle of its floor is, in metres east, up and south.
  #[must_use]
  pub fn origin(&self) -> [f64; 3] {
    self.origin
  }

  /// Where someone coming down the way in stands, on the map, in metres.
  #[must_use]
  pub fn way_in(&self) -> [f64; 3] {
    let (x, z) = self.level.way_in;

    [self.origin[0] + x, self.origin[1], self.origin[2] + z]
  }

  /// Moves the vermin on by a frame of `dt` seconds and adds each to `living`.
  pub fn step(&mut self, dt: f64, random: &mut impl FnMut() -> f64, living: &mut Vec<Living>) {
    let level = &self.level;
    let [ox, oy, oz] = self.origin;

    self.vermin.update(dt, |x, z| level.blocked(x, z), random);

    for bat in self.vermin.bats() {
      let [x, y, z] = bat.position;

      living.push(Living {
        kind: LifeKind::Bat,
        variant: 0,
        at: [ox + x, oy + y, oz + z],
        turn: [bat.turn, 0.0, 0.0],
        size: [1.0; 3],
        pose: LivingPose::Bones(vec![
          BoneTurn::REST,
          BoneTurn::about_z(-bat.flap),
          BoneTurn::about_z(bat.flap),
        ]),
        dyes: [UNDYED; 7],
        pieces: 0,
      });
    }

    for rat in self.vermin.rats() {
      living.push(Living {
        kind: LifeKind::Rat,
        variant: 0,
        at: [ox + rat.x, oy, oz + rat.z],
        turn: [rat.turn, 0.0, 0.0],
        size: [1.0; 3],
        pose: LivingPose::Bones(Vec::new()),
        dyes: [UNDYED; 7],
        pieces: 0,
      });
    }
  }
}
