//! A shipped walk route walked to its end over Meridian as the bench walks it.

use std::path::Path;
use std::sync::{Arc, LazyLock};

use game::{BenchPilot, BenchRoute, Land, land_solids};
use rules::whereabouts::whereabouts;
use world::WorldSampler;

use super::meridian::meridian;

/// Width over height of the display this is built on, 3456 by 2234.
const ASPECT: f64 = 3456.0 / 2234.0;

/// The tide at mean sea level, in meters above it: no shipped walk turns on the tide.
const MEAN_TIDE: f64 = 0.0;

/// Meridian's land, with its models built once for every route walked here.
static LAND: LazyLock<Arc<Land>> = LazyLock::new(|| Arc::new(Land::new(meridian(), 1.0)));

/// Where one shipped walk went: the avatar stopped by everything the bench draws, as in
/// `game --bench`.
pub(crate) struct WalkedRoute {
  /// What the bench prints of the walk: how far it went and how many waypoints it reached.
  pub(crate) summary: String,
  /// Where the avatar stood in each frame, in tiles east and south.
  pub(crate) places: Vec<(f64, f64)>,
  /// The terrain under the avatar in each frame, by the id the manifest gives it.
  terrains: Vec<String>,
}

impl WalkedRoute {
  /// The walk of the route in `file`, a path from this crate's folder (`native/game`).
  pub(crate) fn of(file: &str) -> Self {
    let world = meridian();
    let sampler = WorldSampler::new(&world).unwrap();
    let route = BenchRoute::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap();
    let solids = land_solids(&world, Some(&LAND));
    let mut pilot = BenchPilot::new(route, world.clone(), solids, ASPECT, MEAN_TIDE).unwrap();
    let (mut places, mut terrains) = (Vec::new(), Vec::new());

    while let Some(frame) = pilot.next_frame().unwrap() {
      let followed = frame.follows.unwrap();
      let (x, y) = (followed.x_tiles, followed.y_tiles);

      terrains.push(
        whereabouts(&world.manifest, &sampler, x, y, 0.0)
          .unwrap()
          .terrain
          .to_owned(),
      );
      places.push((x, y));
    }

    Self {
      summary: pilot.summary(),
      places,
      terrains,
    }
  }

  /// Meridian's land, the same the walk was stopped by, to look its landmarks up in.
  pub(crate) fn land() -> Arc<Land> {
    Arc::clone(&LAND)
  }

  /// The share of the walk's frames spent on the terrain `id`, 0 to 1.
  pub(crate) fn share_on(&self, id: &str) -> f64 {
    let on = self
      .terrains
      .iter()
      .filter(|terrain| *terrain == id)
      .count();

    f64::from(u32::try_from(on).unwrap()) / f64::from(u32::try_from(self.terrains.len()).unwrap())
  }

  /// The nearest the avatar came to the place (`x`, `y`), in tiles.
  pub(crate) fn nearest_to(&self, x: f64, y: f64) -> f64 {
    self
      .places
      .iter()
      .map(|place| (place.0 - x).hypot(place.1 - y))
      .fold(f64::INFINITY, f64::min)
  }
}
