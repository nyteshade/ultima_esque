//! `--landmark NAME --below`: a look round the first level of the dungeon under a cave or
//! ruins, its torches lit and its vermin about.

use std::sync::Arc;

use models::{DungeonKind, DungeonLevel, LodChain, Modelled};
use render::{Camera, Lamp, LitRoom, LooseThing, ModelId};
use rules::color::srgb_to_linear;
use rules::interiors::climate::climate_around;
use rules::interiors::dungeon::{CELL, GRID, LevelPlan, WALL_HEIGHT};
use rules::interiors::{DungeonStyle, PlaceKey, entry_for};
use world::{World, WorldSampler};

use super::dungeon_life::DungeonLife;
use super::look::hex_color;
use super::sea_life::turned_yxz;
use crate::game_error::GameError;
use crate::land::{Land, Making};

/// How far under its mouth's ground a dungeon's first level lies, in metres: deep enough
/// that no hill over it reaches down into its chambers.
const UNDERGROUND: f64 = 60.0;

/// How high above the floor the eye of someone standing at the way in is, in metres.
const EYE_HEIGHT: f64 = 1.6;

/// How much nearer the way down than the way in the eye looks, as a share of the way: a
/// little way along, so the first chamber and the passage out of it are in view.
const LOOK_ALONG: f64 = 0.25;

/// How large a torch's flame is as the source of its light, in metres, and how wide and
/// tall its flame is drawn.
const TORCH_SOURCE: f64 = 0.05;
/// See [`TORCH_SOURCE`].
const TORCH_FLAME: [f64; 2] = [0.09, 0.22];

/// How far a dungeon's torch reaches and the power of the distance it falls off by. Same
/// values as the `PointLight(color, power, 20, 1.8)` of dungeon.js.
const TORCH_REACH: f64 = 20.0;
/// See [`TORCH_REACH`].
const TORCH_DECAY: f64 = 1.8;

/// How much of a room's full light all round a dungeon level has: a quarter, what its few
/// torches throw back from dark rock, so the chambers between them are dark.
const ALL_ROUND: f64 = 0.25;

/// A torch's colour where its plan's is unreadable: a flame's orange.
const TORCH: [u8; 3] = [0xff, 0xa0, 0x50];

/// How thick the rock round a level's chambers is taken to be, for the room light, in
/// metres: a cell, the least that parts two passages.
const ROCK: f64 = CELL;

/// What a look round a dungeon level holds: the level and its vermin, its model, the eye,
/// its torches and the room its light all round is.
#[derive(Debug, Clone)]
pub struct DungeonView {
  /// What the level is made of.
  pub style: DungeonStyle,
  /// What the readout calls the level ("cavern, level 1").
  pub title: String,
  /// The level and its vermin.
  pub life: DungeonLife,
  /// The level's model, by the number the land's book gives it.
  pub model: (ModelId, Arc<LodChain>),
  /// Where the picture is taken from.
  pub camera: Camera,
  /// The torches.
  pub lamps: Vec<Lamp>,
  /// The level, as a room the light inside is its own in.
  pub room: LitRoom,
}

impl DungeonView {
  /// The level as a thing on the map.
  #[must_use]
  pub fn thing(&self) -> LooseThing {
    LooseThing {
      model: self.model.0,
      place: self.life.origin(),
      turn: turned_yxz(0.0, 0.0, 0.0),
      scale: 1.0,
      tint: [1.0; 3],
      leaf_tint: [1.0; 3],
      level: None,
    }
  }
}

/// The name the land's book keeps a dungeon level's model under. The same level always
/// gives the same name, so two mouths over one dungeon are drawn from one model, and a
/// caller can ask whether a level is built without laying it out.
#[must_use]
pub fn level_model_name(style: DungeonStyle, seed: u32, level: u32) -> String {
  format!("dungeon/{}/{seed}/{level}", style.id())
}

/// The first level under the landmark named `name` (whole, without regard to case), or
/// `None` where that landmark has no dungeon.
///
/// A level not built yet is built here, on the thread that asks, and waited for: that is
/// a few hundred milliseconds in a debug build and a few tens in a release one. It is
/// then kept, so a second ask lays nothing out. A thread that draws asks
/// [`below_landmark_by`] with [`Making::OnlyBuilt`] instead.
///
/// # Errors
///
/// [`GameError::Argument`] for a name no landmark has, [`GameError::World`] or
/// [`GameError::Rules`] when the world cannot be read where the landmark is.
pub fn below_landmark(
  world: &World,
  land: &Land,
  name: &str,
) -> Result<Option<DungeonView>, GameError> {
  below_landmark_by(world, land, name, Making::Build)
}

/// As [`below_landmark`], laying a level out and building its model only if `making`
/// lets it: with [`Making::OnlyBuilt`], a level that is not built yet gives `None` and
/// nothing is built, so the asker can take it once a worker thread has built it.
///
/// # Errors
///
/// [`GameError::Argument`] for a name no landmark has, [`GameError::World`] or
/// [`GameError::Rules`] when the world cannot be read where the landmark is.
pub fn below_landmark_by(
  world: &World,
  land: &Land,
  name: &str,
  making: Making,
) -> Result<Option<DungeonView>, GameError> {
  let manifest = &world.manifest;
  let wanted = name.to_lowercase();
  let landmark = manifest
    .landmarks
    .iter()
    .find(|landmark| landmark.name.to_lowercase() == wanted)
    .ok_or_else(|| GameError::Argument(format!("--landmark {name}: no landmark of that name")))?;
  let sampler = WorldSampler::new(world)?;
  let climate = climate_around(manifest, &sampler, landmark.x, landmark.y)?;
  let Some(PlaceKey::Dungeon { style, seed, level }) =
    entry_for(&landmark.model, landmark.x, landmark.y, climate)
  else {
    return Ok(None);
  };
  let model_name = level_model_name(style, seed, level);
  let book = land.book();

  // The level's model is what a worker thread has built, so its being in the book is how
  // a thread that must not build knows the level is ready. Laying a level out costs as
  // much as building its model, so this is asked before the level is laid out at all.
  if making == Making::OnlyBuilt && book.extra_built(&model_name).is_none() {
    return Ok(None);
  }

  // The level itself is laid out once and kept by the land, under the same name as its
  // model: a second visit reads what is kept rather than laying the level out again on
  // the thread that asks.
  let (plan, laid) = match making {
    Making::Build => land.dungeons().laid_out(&model_name, || {
      let kind = match style {
        DungeonStyle::Cave => DungeonKind::Cave,
        DungeonStyle::Crypt => DungeonKind::Crypt,
      };

      (
        LevelPlan::new(style, seed, level),
        DungeonLevel::new(kind, seed, level),
      )
    }),
    // A model is only ever built after its level is kept, so nothing can have been
    // laid out between the check above and here; giving up all the same rather than
    // laying a level out on the thread that asked.
    Making::OnlyBuilt => match land.dungeons().kept(&model_name) {
      Some(kept) => kept,
      None => return Ok(None),
    },
  };

  let tile = manifest.tile_size_meters;
  let ground = sampler.height_at(landmark.x, landmark.y) * tile;
  let origin = [landmark.x * tile, ground - UNDERGROUND, landmark.y * tile];
  let life = DungeonLife::of(plan, laid, origin);
  let style_name = match style {
    DungeonStyle::Cave => "cavern",
    DungeonStyle::Crypt => "crypt",
  };
  let model = match making {
    Making::Build => Some(book.extra(&model_name, |quality| life.level().lods(quality))),
    // Nothing can have been built between the check above and here, since the book never
    // forgets a model; giving up all the same rather than unwrapping.
    Making::OnlyBuilt => book.extra_built(&model_name),
  };
  let Some(model) = model else {
    return Ok(None);
  };

  let [ix, iy, iz] = life.way_in();
  let (down_x, down_z) = life.level().way_down;
  let eye = [ix, iy + EYE_HEIGHT, iz];
  let toward = [
    ix + (origin[0] + down_x - ix) * LOOK_ALONG,
    iy + EYE_HEIGHT,
    iz + (origin[2] + down_z - iz) * LOOK_ALONG,
  ];
  let lamps = life
    .lights()
    .iter()
    .map(|light| Lamp {
      at: [
        origin[0] + light.x,
        origin[1] + light.y,
        origin[2] + light.z,
      ],
      color: srgb_to_linear(hex_color(light.color).unwrap_or(TORCH)),
      power: light.power,
      reach: TORCH_REACH,
      decay: TORCH_DECAY,
      radius: TORCH_SOURCE,
      flame: TORCH_FLAME,
      room: Some(0),
      facing: None,
      window: false,
    })
    .collect();
  let half = f64::from(GRID) * CELL / 2.0;

  Ok(Some(DungeonView {
    style,
    title: format!("{}, level {level}", style_name),
    life,
    model,
    camera: Camera::looking_at(eye, toward),
    lamps,
    room: LitRoom {
      middle: [origin[0], origin[1] + WALL_HEIGHT / 2.0, origin[2]],
      half: [half, WALL_HEIGHT, half],
      turn: 0.0,
      wall: ROCK,
      all_round: ALL_ROUND,
    },
  }))
}
