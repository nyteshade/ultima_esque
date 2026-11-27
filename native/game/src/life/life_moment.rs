//! What life is told of one frame.

use render::SceneAir;
use rules::day_clock::DayClock;
use rules::interiors::hours::abed;
use rules::models::lamp_glow::lamp_glow;
use rules::water_surface::Sea;
use rules::whereabouts::whereabouts;
use world::{World, WorldSampler};

use crate::bench::BenchFrame;
use crate::game_error::GameError;
use crate::weather::WeatherNow;

/// Where to look round a place for the sea, in tiles, to tell whether it is on a coast:
/// the four points five tiles off. Same values as `SEAWARD` in main.js.
const SEAWARD: [[f64; 2]; 4] = [[5.0, 0.0], [-5.0, 0.0], [0.0, 5.0], [0.0, -5.0]];

/// How far under the sea, in tiles, ground must be to count as open sea and not
/// shallows. Same value as `SEA_DEPTH` in main.js.
const SEA_DEPTH: f64 = 0.3;

/// How much of the air blowing dust has to fill to ground the birds entirely: they fly
/// less as it thickens, and not at all from two fifths up. Same figure as the
/// `Math.min(1, dusty * 2.5)` of atmosphere.js.
const DUST_GROUNDS: f64 = 2.5;

/// Everything the life of the world is told of one frame: how long it lasted, the day and
/// the weather, and where the avatar and the camera are.
#[derive(Debug, Clone, PartialEq)]
pub struct LifeMoment {
  /// How long the frame lasted, in seconds.
  pub dt: f64,
  /// The water's clock, in seconds: what everything that keeps time by the clock reads.
  pub seconds: f64,
  /// The hour of the day, 0–24.
  pub hour: f64,
  /// How much daylight there is, 0–1.
  pub day: f64,
  /// How much of a settlement is abed, 0–1 (`rules::interiors::hours::abed`).
  pub abed: f64,
  /// How brightly the lamps glow (`rules::models::lamp_glow::lamp_glow`).
  pub lamp: f64,
  /// How hard rain or snow is falling, and how hard the wind blows, each 0–1.
  pub fall: f64,
  /// See [`LifeMoment::fall`].
  pub wind: f64,
  /// How much the birds fly in this weather, 0–1: by day in fair air.
  pub birds_out: f64,
  /// True where what falls is snow.
  pub freezing: bool,
  /// Catalog ID of the terrain under the avatar, or under the camera with none.
  pub terrain: String,
  /// True while the camera is under the sea.
  pub underwater: bool,
  /// 1 within five tiles of open sea, where the birds are gulls; else 0.
  pub coast: f64,
  /// Where the avatar is, in tiles east and south, and its height in metres; the free
  /// camera's place when there is none.
  pub avatar: [f64; 3],
  /// Whether an avatar is walked at all (not the free camera), and whether it is under a
  /// roof.
  pub walked: bool,
  /// See [`LifeMoment::walked`].
  pub indoors: bool,
  /// Where the camera is, in metres east, up and south.
  pub camera: [f64; 3],
  /// The sea at this moment.
  pub sea: Sea,
}

impl LifeMoment {
  /// The moment of a frame `dt` seconds long, seen as `view` shows it, at `clock`'s hour,
  /// in `weather`, under `air`.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] when the world's grids are not the size its manifest says, or
  /// [`GameError::Rules`] when there is no terrain to read where the avatar is.
  pub fn of(
    world: &World,
    dt: f64,
    clock: &DayClock,
    view: &BenchFrame,
    weather: &WeatherNow,
    air: &SceneAir,
  ) -> Result<Self, GameError> {
    let manifest = &world.manifest;
    let tile = manifest.tile_size_meters;
    let sampler = WorldSampler::new(world)?;
    let camera = [
      view.camera.east_meters,
      view.camera.height_meters,
      view.camera.south_meters,
    ];
    let avatar = view
      .follows
      .map_or([camera[0] / tile, camera[2] / tile, camera[1]], |avatar| {
        [avatar.x_tiles, avatar.y_tiles, avatar.altitude_meters]
      });
    let here = whereabouts(manifest, &sampler, avatar[0], avatar[1], avatar[2])?;
    let conditions = &weather.conditions;
    let coast = SEAWARD.iter().any(|[east, south]| {
      sampler.height_at(avatar[0] + east, avatar[1] + south) < manifest.sea_level - SEA_DEPTH
    });
    let day = air.daylight.day;
    let hidden = air.under_sea || here.freezing;

    Ok(Self {
      dt,
      seconds: view.water.seconds,
      hour: clock.hour,
      day,
      abed: abed(clock.hour),
      lamp: lamp_glow(day),
      fall: conditions.fall,
      wind: conditions.wind,
      birds_out: if hidden {
        0.0
      } else {
        day * (1.0 - conditions.fall) * (1.0 - (air.air.dust * DUST_GROUNDS).min(1.0))
      },
      freezing: here.freezing,
      terrain: here.terrain.to_owned(),
      underwater: air.under_sea,
      coast: if coast { 1.0 } else { 0.0 },
      avatar,
      walked: view.follows.is_some(),
      indoors: view.follows.is_some_and(|avatar| avatar.indoors),
      camera,
      sea: Sea::of(manifest, view.water.seconds, view.water.tide_meters),
    })
  }

  /// Where the avatar is, in metres east and south.
  #[must_use]
  pub fn avatar_meters(&self, tile: f64) -> [f64; 2] {
    [self.avatar[0] * tile, self.avatar[1] * tile]
  }
}
