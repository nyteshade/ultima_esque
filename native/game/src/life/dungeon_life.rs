//! A dungeon level and the small things that live in its dark: bats circling under the
//! roof of each chamber and rats scurrying along the floor (`rules::interiors::dungeon::
//! VerminRun`, the port of vermin-run.js).

use models::{DungeonKind, DungeonLevel, LifeKind};
use render::{BoneTurn, Living, LivingPose};
use rules::interiors::DungeonStyle;
use rules::interiors::dungeon::{LevelPlan, VerminRun};
use rules::interiors::furnishing::ItemLight;

/// A dye of no colour of its own: vermin keep their own colours.
const UNDYED: [f64; 4] = [1.0, 1.0, 1.0, 0.0];

/// One dungeon level as it stands somewhere on the map, with its vermin.
#[derive(Debug, Clone)]
pub struct DungeonLife {
  /// The level: its layout, its rock and what lies about.
  level: DungeonLevel,
  /// Its bats and rats.
  vermin: VerminRun,
  /// Its torches and glowing growths, from the browser's plan of the level.
  lights: Vec<ItemLight>,
  /// Where the middle of its floor is, in metres east, up and south.
  origin: [f64; 3],
}

impl DungeonLife {
  /// Level `number` (from 1) of the dungeon of `style` with `seed`, its floor's middle at
  /// `origin`, with its vermin in their chambers.
  #[must_use]
  pub fn new(style: DungeonStyle, seed: u32, number: u32, origin: [f64; 3]) -> Self {
    let plan = LevelPlan::new(style, seed, number);
    let kind = match style {
      DungeonStyle::Cave => DungeonKind::Cave,
      DungeonStyle::Crypt => DungeonKind::Crypt,
    };

    Self {
      level: DungeonLevel::new(kind, seed, number),
      vermin: VerminRun::new(&plan.dens, plan.vermin_seed),
      lights: plan.lights,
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
    &self.lights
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
