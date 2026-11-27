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

/// How near a waypoint the walk must come to have reached it, in tiles. Same value as
/// `ARRIVAL_TILES` in `src/bench/route_walk.rs`.
const ARRIVAL_TILES: f64 = 0.5;

/// The fastest the walk swings round toward the next waypoint, in radians a second. Same
/// value as `CAMERA_TURN_PER_SECOND` in `src/bench/route_walk.rs`.
const TURN_PER_SECOND: f64 = std::f64::consts::FRAC_PI_2;

/// Running and walking speeds on open ground, in tiles a second: the fastest the avatar
/// goes. Same values as `RUN_SPEED` and `WALK_SPEED` in avatar.js.
const RUN_SPEED: f64 = 3.0;
/// See [`RUN_SPEED`].
const WALK_SPEED: f64 = 0.5;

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

  /// Requires this walk to have reached every waypoint of the route in `file` over about
  /// the way they lie: see [`reached_all`]. Returns the waypoints reached.
  pub(crate) fn assert_reached_all(&self, file: &str) -> usize {
    reached_all(&self.summary, file)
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

  /// The terrain under the avatar in the walk's first frame and in its last.
  pub(crate) fn first_and_last_terrain(&self) -> (&str, &str) {
    (
      self.terrains.first().unwrap(),
      self.terrains.last().unwrap(),
    )
  }

  /// How many times the walk went onto the terrain `id` from other ground: the fields it
  /// entered, for farmland.
  pub(crate) fn entries_onto(&self, id: &str) -> usize {
    self
      .terrains
      .windows(2)
      .filter(|pair| pair[0] != id && pair[1] == id)
      .count()
      + usize::from(self.terrains.first().is_some_and(|first| first == id))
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

/// How far a walk went, in tiles, as its `summary` gives it (`BenchPilot::summary`).
pub(crate) fn walked_tiles(summary: &str) -> f64 {
  summary
    .split(" of ")
    .nth(1)
    .and_then(|rest| rest.split(' ').next())
    .unwrap_or_else(|| panic!("{summary}"))
    .parse()
    .unwrap()
}

/// Requires a walk of the route in `file`, as its `summary` gives it
/// (`BenchPilot::summary`), to have reached every waypoint, and to have gone about as far
/// as its waypoints lie apart: no less than that less the half tile short of each that
/// counts as reaching it, and no more than that and one whole turning circle at each
/// waypoint (the walk turns no faster than [`TURN_PER_SECOND`], so a waypoint inside its
/// circle is reached by going round). Returns the waypoints reached.
pub(crate) fn reached_all(summary: &str, file: &str) -> usize {
  let BenchRoute::Walk(route) =
    BenchRoute::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
  else {
    panic!("{file} is a flight");
  };
  let legs = route.waypoints_tiles.len() - 1;
  let path: f64 = route
    .waypoints_tiles
    .windows(2)
    .map(|pair| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]))
    .sum();
  let speed = if route.running { RUN_SPEED } else { WALK_SPEED };
  let circle = std::f64::consts::TAU * speed / TURN_PER_SECOND;
  let kind = if route.running { "run" } else { "walk" };
  let reached = format!(" tiles that reached {legs} of {legs} waypoints");
  let walked: f64 = summary
    .strip_prefix(&format!("a {kind} of "))
    .and_then(|rest| rest.strip_suffix(&reached))
    .unwrap_or_else(|| panic!("{file}: {summary}"))
    .parse()
    .unwrap();
  // The summary gives the length to a tenth of a tile.
  let rounding = 0.05;
  let fewest = path - ARRIVAL_TILES * f64::from(u32::try_from(legs).unwrap()) - rounding;
  let most = path + circle * f64::from(u32::try_from(legs).unwrap()) + rounding;

  assert!(
    (fewest..=most).contains(&walked),
    "{file}: walked {walked} tiles of a way {path} tiles long"
  );

  legs
}
