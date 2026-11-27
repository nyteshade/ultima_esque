//! Everything alive in the world, stepped once a frame by every way of drawing one.

use std::collections::BTreeMap;
use std::sync::Arc;

use models::{Camp, Cog, LodChain, Modelled};
use render::{Gpu, Lamp, Living, LooseThing, ModelId, Scene};
use rules::keys::Speech;
use world::rng::Mulberry32;
use world::wrap::nearest_wrapped_delta;
use world::{World, WorldSampler};

use super::figure_gaits::FigureGaits;
use super::households::Households;
use super::life_moment::LifeMoment;
use super::road_life::RoadLife;
use super::sea_life::{SeaLife, turned_yxz};
use super::talk::{Hail, hail_near};
use super::town_life::TownLife;
use super::wild_life::WildLife;
use super::working_life::WorkingLife;
use crate::game_error::GameError;
use crate::land::{Land, LandSolids};

/// The seed of the run's own numbers, which the rules that the browser hands
/// `Math.random` are handed instead: any fixed number serves, so that a screenshot or a
/// bench sees the same animals every run.
const SEED: u32 = 0x6c69_6665;

/// The models of the rigid things life brings: a ship and a camp, by the numbers the
/// land's book gives them.
struct LifeModels {
  /// The ship.
  cog: (ModelId, Arc<LodChain>),
  /// The camp.
  camp: (ModelId, Arc<LodChain>),
}

/// Everything alive in the world near the avatar: the animals of the open country, the
/// travellers and ships, the people at their work, the townsfolk and the households, as
/// the ported rules move them. Each frame it is stepped by [`LifeRun::step`] and its
/// living things, rigid things and lights handed to the scene.
pub struct LifeRun<'world> {
  /// The world, as the rules read it.
  world: &'world World,
  /// The world's grids.
  sampler: &'world WorldSampler<'world>,
  /// What stands on the land, where settlements and buildings are; `None` on bare ground.
  land: Option<Arc<Land>>,
  /// Where that land is solid to someone walking.
  solids: Option<Arc<LandSolids>>,
  /// The run's own numbers, for the rules that draw at random.
  random: Mulberry32,
  /// Every figure's gait.
  gaits: FigureGaits,
  /// The animals of the open country.
  wild: WildLife<'world>,
  /// The travellers on the roads.
  road: RoadLife<'world>,
  /// The ships at sea.
  sea: SeaLife<'world>,
  /// The people at their work out of doors.
  work: WorkingLife,
  /// The townsfolk and yard animals.
  towns: TownLife,
  /// The households.
  homes: Households,
  /// The ship's and the camp's models, and whether the scene has been handed them.
  models: Option<(LifeModels, bool)>,
  /// This frame's living things.
  living: Vec<Living>,
  /// This frame's rigid things: ships and camps.
  loose: Vec<LooseThing>,
  /// This frame's lights: the campfires'.
  lamps: Vec<Lamp>,
  /// Who can be spoken to in the settlements this frame, where they are in metres, and
  /// their post.
  talkers: Vec<([f64; 2], Option<&'static str>)>,
  /// What was last said to the avatar.
  speech: Speech,
}

impl<'world> LifeRun<'world> {
  /// Nothing alive met yet in `world`, whose grids `sampler` reads, on `land` (`None`
  /// for bare ground) that is solid as `solids` says.
  #[must_use]
  pub fn new(
    world: &'world World,
    sampler: &'world WorldSampler<'world>,
    land: Option<Arc<Land>>,
    solids: Option<Arc<LandSolids>>,
  ) -> Self {
    let manifest = &world.manifest;
    let models = land.as_ref().map(|land| {
      let book = land.book();

      (
        LifeModels {
          cog: book.extra("life/cog", |quality| Cog.lods(quality)),
          camp: book.extra("life/camp", |quality| Camp.lods(quality)),
        },
        false,
      )
    });

    Self {
      world,
      sampler,
      land,
      solids,
      random: Mulberry32::new(SEED),
      gaits: FigureGaits::new(),
      wild: WildLife::new(manifest, sampler),
      road: RoadLife::new(manifest, sampler),
      sea: SeaLife::new(manifest, sampler),
      work: WorkingLife::new(),
      towns: TownLife::new(),
      homes: Households::new(),
      models,
      living: Vec::new(),
      loose: Vec::new(),
      lamps: Vec::new(),
      talkers: Vec::new(),
      speech: Speech::new(),
    }
  }

  /// Moves everything alive on by the moment's frame.
  ///
  /// # Errors
  ///
  /// [`GameError::Rules`] when a rule is given a place that is no number.
  pub fn step(&mut self, moment: &LifeMoment) -> Result<(), GameError> {
    let manifest = &self.world.manifest;
    let world = (manifest, self.sampler);
    let rng = &mut self.random;
    let mut random = || rng.next_f64();

    self.living.clear();
    self.loose.clear();
    self.lamps.clear();
    self.talkers.clear();
    self.speech.tick(moment.dt);
    self
      .wild
      .step(world, moment, &mut random, &mut self.living)?;

    let fires = self
      .road
      .step(moment, &mut self.gaits, &mut self.living, &mut self.lamps);

    self.work.step(
      world,
      self.land.as_ref(),
      moment,
      &mut self.gaits,
      &mut self.living,
    );

    if let Some(land) = &self.land {
      let solids = self.solids.as_deref();
      let mut abroad = Vec::new();

      self.towns.step(
        world,
        (land, solids),
        moment,
        &mut self.gaits,
        &mut random,
        (&mut self.living, &mut abroad),
      );
      self.talkers.extend(abroad.into_iter().map(|at| (at, None)));
      self.talkers.extend(self.homes.step(
        world,
        (land, solids),
        moment,
        &mut self.gaits,
        &mut self.living,
      ));
    }

    if let Some((models, _)) = &self.models {
      self.loose.extend(self.sea.step(moment, models.cog.0));
      self.loose.extend(fires.iter().map(|fire| LooseThing {
        model: models.camp.0,
        place: fire.at,
        turn: turned_yxz(0.0, 0.0, 0.0),
        scale: 1.0,
        tint: [1.0; 3],
        leaf_tint: [1.0; 3],
        level: None,
      }));
    }

    self.gaits.end_frame();

    Ok(())
  }

  /// One frame of a bench or the window in one call: steps everything alive by
  /// `moment`, adds its ships and camps to `loose`, and gives the frame's lights, `rooms`
  /// (the land's) with the campfires', the nearest to the camera first.
  ///
  /// # Errors
  ///
  /// As [`LifeRun::step`].
  pub fn frame(
    &mut self,
    moment: &LifeMoment,
    loose: &mut Vec<LooseThing>,
    rooms: &[Lamp],
  ) -> Result<Vec<Lamp>, GameError> {
    self.step(moment)?;
    loose.extend_from_slice(&self.loose);

    Ok(self.lamps(rooms, moment.camera))
  }

  /// Hands the scene the models of the rigid things life brings, the first time it is
  /// asked.
  ///
  /// # Errors
  ///
  /// [`GameError::Render`] if the GPU rejected an upload.
  pub fn add_models(&mut self, gpu: &Gpu, scene: &mut Scene) -> Result<(), GameError> {
    if let Some((models, added)) = &mut self.models
      && !*added
    {
      for (id, chain) in [&models.cog, &models.camp] {
        scene.add_model(gpu, *id, chain)?;
      }

      *added = true;
    }

    Ok(())
  }

  /// This frame's living things.
  #[must_use]
  pub fn living(&self) -> &[Living] {
    &self.living
  }

  /// This frame's rigid things: ships and camps.
  #[must_use]
  pub fn loose(&self) -> &[LooseThing] {
    &self.loose
  }

  /// This frame's lights: `rooms`, the room lights of the land, with the campfires'
  /// among them, the nearest to the camera first.
  #[must_use]
  pub fn lamps(&self, rooms: &[Lamp], camera: [f64; 3]) -> Vec<Lamp> {
    let manifest = &self.world.manifest;
    let tile = manifest.tile_size_meters;
    let (width, depth) = (
      f64::from(manifest.width_tiles) * tile,
      f64::from(manifest.height_tiles) * tile,
    );
    let away = |lamp: &Lamp| {
      nearest_wrapped_delta(lamp.at[0], camera[0], width)
        .hypot(lamp.at[1] - camera[1])
        .hypot(nearest_wrapped_delta(lamp.at[2], camera[2], depth))
    };
    let mut lamps: Vec<Lamp> = rooms.iter().chain(&self.lamps).copied().collect();

    lamps.sort_by(|a, b| away(a).total_cmp(&away(b)));

    lamps
  }

  /// Who the avatar would speak to if E were pressed now, if anyone.
  #[must_use]
  pub fn hail(&self, moment: &LifeMoment, flying: bool) -> Option<Hail> {
    hail_near(
      self.world,
      self.sampler,
      &self.road,
      &self.talkers,
      moment,
      flying,
    )
  }

  /// E: speaks to whoever is near, if anyone, and keeps what they say to show.
  pub fn speak(&mut self, moment: &LifeMoment, flying: bool) {
    if let Some(hail) = self.hail(moment, flying) {
      self.speech.say(&hail.reply(moment));
    }
  }

  /// What the avatar has just been told, in quotation marks, or a prompt to speak when
  /// someone is near enough, or nothing.
  #[must_use]
  pub fn words(&self, moment: &LifeMoment, flying: bool) -> String {
    let said = self.speech.speech();

    if !said.is_empty() {
      return said;
    }

    self
      .hail(moment, flying)
      .map_or_else(String::new, |_| PROMPT.to_owned())
  }

  /// What this frame holds, for a screenshot's report: how many of each kind of living
  /// thing, and where the nearest of each is from `from` (metres east, up and south), in
  /// tiles.
  #[must_use]
  pub fn describe(&self, from: [f64; 3]) -> String {
    let tile = self.world.manifest.tile_size_meters;
    let mut kinds: BTreeMap<&'static str, (u32, f64, [f64; 2])> = BTreeMap::new();

    for thing in &self.living {
      let away = (thing.at[0] - from[0]).hypot(thing.at[2] - from[2]);
      let entry = kinds
        .entry(thing.kind.name())
        .or_insert((0, f64::INFINITY, [0.0; 2]));

      entry.0 += 1;

      if away < entry.1 {
        entry.1 = away;
        entry.2 = [thing.at[0] / tile, thing.at[2] / tile];
      }
    }

    let kinds: Vec<String> = kinds
      .iter()
      .map(|(name, (count, away, [x, y]))| {
        format!("{count} {name} (nearest {away:.0} m off, at {x:.1},{y:.1})")
      })
      .collect();

    let fire = self
      .lamps
      .iter()
      .min_by(|a, b| {
        let away = |lamp: &Lamp| (lamp.at[0] - from[0]).hypot(lamp.at[2] - from[2]);

        away(a).total_cmp(&away(b))
      })
      .map_or_else(String::new, |lamp| {
        format!(
          ", the nearest at {:.1},{:.1}",
          lamp.at[0] / tile,
          lamp.at[2] / tile
        )
      });

    format!(
      "life: {}; {} ships and camps; {} campfires{fire}",
      if kinds.is_empty() {
        "nothing alive in sight".to_owned()
      } else {
        kinds.join(", ")
      },
      self.loose.len(),
      self.lamps.len()
    )
  }

  /// How many living things this frame holds, for a bench's report.
  #[must_use]
  pub fn count(&self) -> u32 {
    u32::try_from(self.living.len()).unwrap_or(u32::MAX)
  }
}

/// What the readout says when someone is near enough to speak to. Same words as main.js.
const PROMPT: &str = "Press E to talk";
