//! The travellers on the roads near the avatar: who is out, who has gone, who camps.

use world::js_number::{hypot, max};
use world::rng::Mulberry32;
use world::wrap::nearest_wrapped_delta;
use world::{Manifest, WorldSampler};

use super::walker::{Fire, Walker};
use crate::frame_step::frame_length;
use crate::people::fire_heard;
use crate::spot::Spot;
use crate::terrain_index::{is_terrain, terrain_index};

/// Most travellers on the roads near the avatar at once. Same value as `COMPANY` in
/// road-walkers.js.
pub const COMPANY: usize = 7;

/// How many travellers stay out on the roads through the night, camped by a fire. Same
/// value as `CAMPERS`.
pub const CAMPERS: usize = 3;

/// How far from the avatar travellers are looked for and kept, in tiles. Same value as
/// `HORIZON`.
pub(super) const HORIZON: f64 = 46.0;

/// How close the avatar must come to a traveller to speak to them, in meters. Same value
/// as `HAIL`.
const HAIL: f64 = 2.4;

/// Terrains a traveller walks on. Same values as `WAYS`.
const WAYS: [&str; 2] = ["road", "bridge"];

/// From a tile's corner to its middle, in tiles. Same value as the `0.5`s in
/// `createRoadWalkers`.
pub(super) const MIDDLE: f64 = 0.5;

/// Seed of where travellers appear, what they wear and which way they turn. Same value
/// as `SEED`.
const SEED: u32 = 246_810;

/// With more daylight than this, 0–1, the roads fill to [`COMPANY`]; with less, to
/// [`CAMPERS`]. Same value as `BUSY_FROM`.
const BUSY_FROM: f64 = 0.4;

/// How long between looks for a new traveller, in seconds. Same value as `LOOKOUT`.
const LOOKOUT: f64 = 1.5;

/// A traveller is dropped once this many times [`HORIZON`] from the avatar. Same value
/// as `LEFT_BEHIND`.
const LEFT_BEHIND: f64 = 1.4;

/// Below this much daylight travellers camp. Same value as `NIGHTFALL`.
const NIGHTFALL: f64 = 0.3;

/// Below this much daylight those with no fire go in. Same value as `INDOORS`.
const INDOORS: f64 = 0.25;

/// The travellers on the roads: `createRoadWalkers` in road-walkers.js.
///
/// A traveller stands on a road tile, picks a neighbouring road tile other than the one
/// it just left, and walks to it. Travellers appear on roads near the avatar and are
/// dropped once left far behind. At nightfall most go in, and the few still out sit down
/// beside a campfire, sleep by it through the small hours and are up before dawn.
/// `ground_at` gives the height to stand at, at a point, all in tiles.
pub struct RoadWalkers<'world, Ground: Fn(f64, f64) -> f64> {
  /// The world manifest.
  pub(super) manifest: &'world Manifest,
  /// World lookups.
  pub(super) sampler: &'world WorldSampler<'world>,
  /// Height to stand at, at a point, all in tiles.
  pub(super) ground_at: Ground,
  /// The numbers the grids hold for the terrains a traveller walks on.
  ways: [Option<usize>; 2],
  /// Where travellers appear, what they wear and which way they turn, from [`SEED`].
  pub(super) rng: Mulberry32,
  /// The travellers on the roads, oldest first.
  pub(super) walkers: Vec<Walker>,
  /// How long until the next look for a new traveller, in seconds.
  search: f64,
  /// How many travellers have appeared: the next one's number.
  pub(super) met: u64,
  /// Time as the frames have counted it, in seconds.
  pub(super) seconds: f64,
}

impl<'world, Ground: Fn(f64, f64) -> f64> RoadWalkers<'world, Ground> {
  /// Nobody on the roads yet, in the world `manifest` describes.
  #[must_use]
  pub fn new(
    manifest: &'world Manifest,
    sampler: &'world WorldSampler<'world>,
    ground_at: Ground,
  ) -> Self {
    Self {
      manifest,
      sampler,
      ground_at,
      ways: WAYS.map(|id| terrain_index(manifest, id)),
      rng: Mulberry32::new(SEED),
      walkers: Vec::new(),
      search: 0.0,
      met: 0,
      seconds: 0.0,
    }
  }

  /// Whether a tile, by its column and row, is road: the terrain at its middle is one, as
  /// the sampler reads it.
  pub(super) fn on_road(&self, x: f64, y: f64) -> bool {
    self
      .ways
      .iter()
      .any(|way| is_terrain(self.sampler, x + MIDDLE, y + MIDDLE, *way))
  }

  /// How far a traveller is from a point, in tiles, by the nearest way round the map.
  fn away_from(&self, walker: &Walker, x: f64, y: f64) -> f64 {
    hypot(
      nearest_wrapped_delta(walker.x, x, f64::from(self.manifest.width_tiles)),
      nearest_wrapped_delta(walker.y, y, f64::from(self.manifest.height_tiles)),
    )
  }

  /// The place among the travellers of the first within speaking distance of a point, in
  /// tiles, if there is one.
  pub(super) fn in_hail(&self, x: f64, y: f64) -> Option<usize> {
    let reach = HAIL / self.manifest.tile_size_meters;

    self
      .walkers
      .iter()
      .position(|walker| self.away_from(walker, x, y) < reach)
  }

  /// The traveller within speaking distance of a point, in tiles, if there is one awake:
  /// someone asleep by their fire is left to sleep. Mirrors `near`.
  #[must_use]
  pub fn near(&self, x: f64, y: f64) -> Option<Spot> {
    self
      .in_hail(x, y)
      .and_then(|at| self.walkers.get(at))
      .filter(|walker| !walker.asleep)
      .map(|walker| Spot {
        x: walker.x,
        y: walker.y,
      })
  }

  /// How loud the nearest burning campfire is from a point, in tiles: 0–1. Mirrors
  /// `fireside`.
  #[must_use]
  pub fn fireside(&self, x: f64, y: f64) -> f64 {
    let tile = self.manifest.tile_size_meters;

    self.walkers.iter().fold(0.0, |loudest, walker| {
      if walker.fire.is_some_and(|fire| fire.burning) {
        max(loudest, fire_heard(self.away_from(walker, x, y) * tile))
      } else {
        loudest
      }
    })
  }

  /// The travellers on the roads, oldest first, as the last frame left them.
  #[must_use]
  pub fn walkers(&self) -> &[Walker] {
    &self.walkers
  }

  /// Moves the travellers on by a frame of `length` seconds, taken as `frame_length` has
  /// it. `avatar` is the avatar's
  /// position in tiles; `day` is how much daylight there is, `abed` how much of everyone
  /// is abed (`crate::interiors::hours::abed`) and `fall` how hard rain or snow is
  /// falling, each 0–1. Mirrors `update`.
  pub fn update(&mut self, length: f64, [x, y]: [f64; 2], day: f64, abed: f64, fall: f64) {
    let dt = frame_length(length);

    self.seconds += dt;
    self.search -= dt;

    // By day the roads fill up. After dark only a few are still out, and those have
    // stopped for the night.
    let company = if day > BUSY_FROM { COMPANY } else { CAMPERS };

    if self.search <= 0.0 && self.walkers.len() < company {
      self.search = LOOKOUT;
      self.look_out(x, y);
    }

    // From the newest traveller to the oldest.
    let mut at = self.walkers.len();

    while at > 0 {
      at -= 1;

      let Some(&walker) = self.walkers.get(at) else {
        break;
      };
      let gone = self.away_from(&walker, x, y) > HORIZON * LEFT_BEHIND;
      let camped = day < NIGHTFALL;
      let fires = self
        .walkers
        .iter()
        .filter(|other| other.fire.is_some())
        .count();
      // Night on the road: a traveller sits down by a fire until morning. Only a few
      // fires burn at once; anyone else still walking at dark goes in.
      let fire = walker.fire.or_else(|| {
        (camped && fires < CAMPERS).then_some(Fire {
          burning: true,
          x: 0.0,
          y: 0.0,
          z: 0.0,
          light: 0.0,
          flame: [0.0; 3],
        })
      });

      if gone || (day < INDOORS && fire.is_none()) {
        self.walkers.remove(at);

        continue;
      }

      let stepped = self.step(
        Walker { fire, ..walker },
        at,
        dt,
        [x, y],
        camped,
        abed,
        fall,
      );

      if let Some(kept) = self.walkers.get_mut(at) {
        *kept = stepped;
      }
    }
  }
}
