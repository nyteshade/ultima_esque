//! The animals of the open world: herds, rabbits, bats, birds, fish and insects, moved by
//! their ported rules and handed to the renderer as living things.

use models::{LifeKind, Species, lying_drop};
use render::{BoneTurn, Living, LivingPose};
use rules::color::srgb_to_linear;
use rules::outdoor_life::{BATS_OVERHEAD, bats_out, insect_country, insects_calm, rabbits_out};
use rules::wildlife::{
  BAT_COLOR, BatColony, BirdFlock, FISH_COLORS, FishSchool, GRAZER_LEGS, GULL_COLOR, HerdRange,
  INLAND_COLOR, InsectSwarm, RABBIT_COATS, RabbitLand, RabbitWarren, SwarmAir, WING_COLORS,
  WINTER_COAT, grazer_kind, grazer_leg,
};
use world::{Manifest, WorldSampler};

use super::life_moment::LifeMoment;
use crate::game_error::GameError;

/// A place is blocked to a rabbit where this much of it is, as `blocked_at` measures:
/// half, the share the herd rule's `BLOCKED_FROM` stops a grazer at.
const BLOCKED_FROM: f64 = 0.5;

/// How far a lying animal's lower legs fold back under it, in radians, beyond the upper
/// legs' own fold (`rules::wildlife::LYING_FOLD`).
const LOWER_FOLD: f64 = 2.3;

/// How far the lower leg follows its upper part's swing, as a share: a foreleg's knee
/// folds as it swings back, a hind leg's hock as it swings forward.
const KNEE_FOLLOWS: f64 = 0.9;

/// How far above its feet the avatar's chest is, in metres, where the camera looks and
/// round which the bats hunt. Same value as the `altitude + 1.5` of main.js's `target`.
const CHEST: f64 = 1.5;

/// A firefly's light, for the accent's glow: bright enough to read as a spark at a few
/// metres against the dark.
const FIREFLY_GLOW: f64 = 6.0;

/// How fast a butterfly's wings beat, in radians a second, and how far they open each
/// way from upright, in radians.
const WING_BEAT: f64 = 22.0;
/// See [`WING_BEAT`].
const WING_OPEN: f64 = 0.9;

/// A dye of no colour of its own, which leaves a part's own colour as it is.
const UNDYED: [f64; 4] = [1.0, 1.0, 1.0, 0.0];

/// A dye of an sRGB colour.
fn dyed(srgb: [u8; 3]) -> [f64; 4] {
  let [red, green, blue] = srgb_to_linear(srgb);

  [red, green, blue, 0.0]
}

/// The dyes of an animal whose coat and underparts are `coat` and `belly`.
fn coated(coat: [f64; 4], belly: [f64; 4]) -> [[f64; 4]; 7] {
  [coat, belly, UNDYED, UNDYED, UNDYED, UNDYED, UNDYED]
}

/// The bones of a beast as the herd and yard rules pose it: each leg's upper part
/// swung as given, the lower following, folded as far as it has lain `down`; and the
/// neck lowered by `neck`.
pub(super) fn beast_bones(legs: [f64; GRAZER_LEGS], neck: f64, down: f64) -> Vec<BoneTurn> {
  let mut bones = vec![BoneTurn::REST, BoneTurn::about_x(neck)];
  let fore = |leg: usize| leg < GRAZER_LEGS / 2;

  bones.extend(legs.iter().map(|&swing| BoneTurn::about_x(swing)));
  bones.extend(legs.iter().enumerate().map(|(leg, &swing)| {
    let (fold, follow) = if fore(leg) {
      (-LOWER_FOLD, swing.max(0.0))
    } else {
      (LOWER_FOLD, swing.min(0.0))
    };

    BoneTurn::about_x(fold * down + KNEE_FOLLOWS * follow * (1.0 - down))
  }));

  bones
}

/// The animals of the open world round the avatar.
pub struct WildLife<'world> {
  /// The herds of the squares round the avatar.
  herds: HerdRange<'world>,
  /// The rabbits in the grass.
  rabbits: RabbitWarren,
  /// The bats that hunt at dusk.
  bats: BatColony,
  /// The flock that wheels in the sky.
  birds: BirdFlock,
  /// The fish round a camera under the sea.
  fish: FishSchool,
  /// Butterflies by day, fireflies by night.
  insects: InsectSwarm,
}

impl<'world> WildLife<'world> {
  /// None of the world's animals met yet.
  #[must_use]
  pub fn new(manifest: &'world Manifest, sampler: &'world WorldSampler<'world>) -> Self {
    let tile = manifest.tile_size_meters;
    let map = [
      f64::from(manifest.width_tiles) * tile,
      f64::from(manifest.height_tiles) * tile,
    ];

    Self {
      herds: HerdRange::new(manifest, sampler),
      rabbits: RabbitWarren::new(),
      bats: BatColony::new(map),
      birds: BirdFlock::new(map),
      fish: FishSchool::new(map),
      insects: InsectSwarm::new(map),
    }
  }

  /// Moves every animal on by the moment's frame and adds each that shows to `living`.
  ///
  /// # Errors
  ///
  /// [`GameError::Rules`] when the herd rule is given a place that is no number.
  pub fn step(
    &mut self,
    world: (&'world Manifest, &'world WorldSampler<'world>),
    moment: &LifeMoment,
    random: &mut impl FnMut() -> f64,
    living: &mut Vec<Living>,
  ) -> Result<(), GameError> {
    let (manifest, sampler) = world;
    let tile = manifest.tile_size_meters;
    let ground = |x: f64, z: f64| sampler.height_at(x / tile, z / tile) * tile;
    let [ax, az] = moment.avatar_meters(tile);
    let dt = moment.dt;

    self
      .herds
      .step(dt, [moment.avatar[0], moment.avatar[1]], moment.day, random)?;

    for (_, _, herd) in self.herds.squares() {
      let Some(herd) = herd else {
        continue;
      };
      let (Some(species), Some((_, kind))) =
        (Species::of_ground(herd.ground), grazer_kind(herd.ground))
      else {
        continue;
      };

      for animal in &herd.animals {
        let size = animal.size / kind.size;
        let legs: [f64; GRAZER_LEGS] = std::array::from_fn(|leg| {
          #[expect(clippy::cast_precision_loss, reason = "a leg's number is under four")]
          let index = leg as f64;

          grazer_leg(index, animal.walking, animal.stride, animal.down)
        });

        living.push(Living {
          kind: LifeKind::Beast(species),
          variant: 0,
          at: [
            animal.x,
            ground(animal.x, animal.z) - lying_drop(species) * size * animal.down,
            animal.z,
          ],
          turn: [animal.heading, 0.0, 0.0],
          size: [size; 3],
          pose: LivingPose::Bones(beast_bones(legs, animal.neck, animal.down)),
          dyes: coated(dyed(kind.coat), dyed(kind.belly)),
          pieces: 0,
        });
      }
    }

    let blocked = |x: f64, y: f64| sampler.blocked_at(x, y) >= BLOCKED_FROM;
    let land = RabbitLand {
      manifest,
      sampler,
      blocked,
    };
    let out = rabbits_out(moment.day, moment.fall, moment.freezing);

    for (index, rabbit) in self
      .rabbits
      .step(dt, [ax, az], out, &land, random)
      .iter()
      .enumerate()
    {
      if !rabbit.visible {
        continue;
      }

      let coat = if rabbit.white {
        WINTER_COAT
      } else {
        RABBIT_COATS[index % RABBIT_COATS.len()]
      };

      living.push(Living {
        kind: LifeKind::Rabbit,
        variant: 0,
        at: [rabbit.x, rabbit.y, rabbit.z],
        turn: [rabbit.turn, rabbit.tilt, 0.0],
        size: [1.0; 3],
        pose: LivingPose::Bones(vec![BoneTurn::REST, BoneTurn::about_x(rabbit.ears)]),
        dyes: coated(dyed(coat), dyed(coat)),
        pieces: 0,
      });
    }

    self.sky(moment, [ax, az], living);
    self.small(moment, [ax, az], ground, living);

    Ok(())
  }

  /// The bats over the avatar, standing at `avatar` metres east and south, and the birds
  /// round the camera.
  fn sky(&mut self, moment: &LifeMoment, avatar: [f64; 2], living: &mut Vec<Living>) {
    let [cx, cy, cz] = moment.camera;
    let out = bats_out(
      moment.day,
      moment.fall,
      &moment.terrain,
      moment.freezing,
      moment.underwater,
    );
    let overhead = moment.avatar[2] + CHEST + BATS_OVERHEAD;
    let bats = self
      .bats
      .step(moment.dt, [avatar[0], overhead, avatar[1]], out);

    for bat in bats.iter().filter(|bat| bat.visible) {
      living.push(Living {
        kind: LifeKind::Bat,
        variant: 0,
        at: [bat.x, bat.y, bat.z],
        turn: [bat.heading, 0.0, 0.0],
        size: [1.0; 3],
        pose: LivingPose::Bones(vec![
          BoneTurn::REST,
          BoneTurn::about_z(-bat.wing),
          BoneTurn::about_z(bat.wing),
        ]),
        dyes: [
          dyed(BAT_COLOR),
          UNDYED,
          UNDYED,
          UNDYED,
          UNDYED,
          UNDYED,
          UNDYED,
        ],
        pieces: 0,
      });
    }

    let flock = self
      .birds
      .step(moment.dt, [cx, cy, cz], moment.birds_out, moment.coast);
    let inland = srgb_to_linear(INLAND_COLOR);
    let gull = srgb_to_linear(GULL_COLOR);
    let plumage =
      [0, 1, 2].map(|channel| inland[channel] + (gull[channel] - inland[channel]) * flock.shore);

    for bird in flock
      .birds
      .iter()
      .filter(|bird| flock.visible && bird.visible)
    {
      living.push(Living {
        kind: LifeKind::Bird,
        variant: 0,
        at: [bird.x, bird.y, bird.z],
        turn: [bird.heading, 0.0, 0.0],
        size: [1.0; 3],
        pose: LivingPose::Bones(vec![
          BoneTurn::REST,
          BoneTurn::about_z(-bird.flap),
          BoneTurn::about_z(bird.flap),
        ]),
        dyes: coated(
          [plumage[0], plumage[1], plumage[2], 0.0],
          [plumage[0], plumage[1], plumage[2], 0.0],
        ),
        pieces: 0,
      });
    }
  }

  /// The fish under the sea round the camera and the insects in the air near the avatar,
  /// standing at `avatar` metres east and south.
  fn small(
    &mut self,
    moment: &LifeMoment,
    avatar: [f64; 2],
    ground: impl Fn(f64, f64) -> f64,
    living: &mut Vec<Living>,
  ) {
    let [cx, _, cz] = moment.camera;
    let sizes = self.fish.sizes();
    let school = self
      .fish
      .step(moment.dt, [cx, cz], moment.underwater, &ground);

    for (index, fish) in school.fish.iter().enumerate() {
      if !school.visible || !fish.visible {
        continue;
      }

      let size = sizes.get(index).copied().unwrap_or(1.0);

      living.push(Living {
        kind: LifeKind::Fish,
        variant: 0,
        at: [fish.x, fish.y, fish.z],
        turn: [fish.heading, 0.0, 0.0],
        size: [size; 3],
        pose: LivingPose::Bones(vec![BoneTurn::REST, BoneTurn::about_y(fish.tail)]),
        dyes: coated(dyed(FISH_COLORS[index % FISH_COLORS.len()]), UNDYED),
        pieces: 0,
      });
    }

    let air = SwarmAir {
      avatar,
      terrain: insect_country(&moment.terrain, moment.underwater),
      day: moment.day,
      calm: insects_calm(moment.fall, moment.wind),
    };
    let swarm = self.insects.step(moment.dt, &air, &ground);

    if !swarm.visible {
      return;
    }

    for (index, insect) in swarm.insects.iter().enumerate() {
      if insect.width <= 0.0 {
        continue;
      }

      #[expect(
        clippy::cast_precision_loss,
        reason = "an insect's number is under forty"
      )]
      let own = index as f64;
      let beat = (moment.seconds * WING_BEAT + own).sin() * WING_OPEN;

      living.push(if swarm.night {
        Living {
          kind: LifeKind::Firefly,
          variant: 0,
          at: [insect.x, insect.y, insect.z],
          turn: [own, 0.0, 0.0],
          size: [1.0; 3],
          pose: LivingPose::Bones(Vec::new()),
          dyes: [
            UNDYED,
            UNDYED,
            UNDYED,
            UNDYED,
            UNDYED,
            [1.0, 1.0, 1.0, FIREFLY_GLOW],
            UNDYED,
          ],
          pieces: 0,
        }
      } else {
        Living {
          kind: LifeKind::Butterfly,
          variant: 0,
          at: [insect.x, insect.y, insect.z],
          turn: [own, 0.0, 0.0],
          size: [1.0; 3],
          pose: LivingPose::Bones(vec![
            BoneTurn::REST,
            BoneTurn::about_z(-beat),
            BoneTurn::about_z(beat),
          ]),
          dyes: coated(dyed(WING_COLORS[index % WING_COLORS.len()]), UNDYED),
          pieces: 0,
        }
      });
    }
  }
}
