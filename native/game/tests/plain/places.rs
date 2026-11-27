//! Places on Meridian found by what the ground there is, never by a tile written down, so
//! that a new survey of the world leaves no test on the wrong ground: the sizes of the map
//! from its manifest, and finders that follow the rules the world tools use
//! (`tools/fixtures/walk-starts.mjs`, `tools/bench/find-routes.mjs`).

use std::path::Path;
use std::sync::LazyLock;

use game::BenchRoute;
use render::ChunkCoord;
use rules::sea_ice::ice_cover;
use rules::water_surface::Sea;
use rules::{Collision, Surface};
use world::{Landmark, World, WorldSampler};

use super::meridian::meridian;

/// Tiles between the places a finder looks at, along each axis. Same value as
/// `LOOK_EVERY` in walk-starts.mjs.
const LOOK_EVERY: usize = 7;

/// Ground a walk on level ground starts on: open country. Same set as `OPEN` in
/// walk-starts.mjs.
const OPEN: [&str; 5] = ["grass", "scrub", "savanna", "tundra", "desert"];

/// How level is level, in meters of rise over the whole way looked along. Same value as
/// `LEVEL_WITHIN` in walk-starts.mjs.
const LEVEL_WITHIN: f64 = 1.5;

/// The least a start stands above the sea, in meters: dry and out of the tide. Same value
/// as `DRY_BY` in walk-starts.mjs.
const DRY_BY: f64 = 0.6;

/// The share of the walk grid's blocked value from which ground is shut, as collision has
/// it. Same value as `BLOCKED_FROM` in walk-starts.mjs.
const BLOCKED_FROM: f64 = 0.5;

/// Steps along a way, in tiles, at which the ground is looked at. Same value as `STEP` in
/// walk-starts.mjs.
const STEP: f64 = 0.25;

/// Side of one of Meridian's tiles, in meters.
pub(crate) fn tile_meters() -> f64 {
  meridian().manifest.tile_size_meters
}

/// Side of one of Meridian's chunks, in meters.
pub(crate) fn chunk_meters() -> f64 {
  f64::from(meridian().manifest.chunk_tiles) * tile_meters()
}

/// How far Meridian runs before it wraps, east and south alike, in meters.
pub(crate) fn map_meters() -> f64 {
  let manifest = &meridian().manifest;

  assert_eq!(manifest.width_tiles, manifest.height_tiles);

  f64::from(manifest.width_tiles) * tile_meters()
}

/// Chunks across Meridian and down it.
pub(crate) fn chunks_across() -> (u32, u32) {
  let manifest = &meridian().manifest;

  (
    manifest.width_tiles / manifest.chunk_tiles,
    manifest.height_tiles / manifest.chunk_tiles,
  )
}

/// The chunk a place on the map, in tiles east and south, is in; the place wraps.
pub(crate) fn chunk_holding(x: f64, y: f64) -> ChunkCoord {
  let manifest = &meridian().manifest;
  let (across, down) = chunks_across();
  let chunk_tiles = f64::from(manifest.chunk_tiles);
  let index = |tiles: f64, count: u32| {
    let column = (tiles / chunk_tiles).floor().rem_euclid(f64::from(count));

    (0..count)
      .find(|index| f64::from(*index) == column)
      .unwrap()
  };

  ChunkCoord {
    cx: index(x, across),
    cy: index(y, down),
  }
}

/// Where the landmark of model `model` that comes first in the manifest's list is in it,
/// and its record.
pub(crate) fn first_of_model(model: &str) -> (usize, Landmark) {
  let landmarks = &meridian().manifest.landmarks;
  let index = landmarks
    .iter()
    .position(|landmark| landmark.model == model)
    .unwrap_or_else(|| panic!("no {model} in the world"));

  (index, landmarks[index].clone())
}

/// The waypoints of a shipped route, a path from this crate's folder (`native/game`).
pub(crate) fn route_waypoints(file: &str) -> Vec<[f64; 2]> {
  match BenchRoute::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap() {
    BenchRoute::Walk(route) => route.waypoints_tiles,
    BenchRoute::Flight(route) => route.waypoints_tiles,
  }
}

/// The run through a forest this checkout ships, laid by find-routes.mjs into the first
/// stand of forest that reaches two tiles round every point of it.
pub(crate) const FOREST_ROUTE: &str = "../bench/routes/through-a-forest.json";

/// The chunk the shipped forest run begins in, at the forest's edge: trees, and the open
/// meadow they stand beside.
pub(crate) fn forest_chunk() -> ChunkCoord {
  let [x, y] = route_waypoints(FOREST_ROUTE)[0];

  chunk_holding(x, y)
}

/// The place of the world's highest ground, in tiles east and south: a vertex of the
/// height grid, so its place is a whole number of vertices from the map's corner.
pub(crate) fn highest_ground() -> (f64, f64) {
  let world = meridian();
  let manifest = &world.manifest;
  let width = usize::try_from(manifest.vertex_width).unwrap();
  let highest = (0..world.heights.len())
    .max_by(|a, b| world.heights[*a].total_cmp(&world.heights[*b]))
    .unwrap();
  let per_tile = f64::from(manifest.vertices_per_tile);
  let vertex = |index: usize| f64::from(u32::try_from(index).unwrap()) / per_tile;

  (vertex(highest % width), vertex(highest / width))
}

/// Open country a walk on the level runs over, in tiles. Same value as `LEVEL_FOR` in
/// `tools/fixtures/cases/meridian-walks.cases.mjs`.
const LEVEL_FOR: f64 = 8.0;

/// How deep the open sea the swimming tests are set down in is, at the least, in meters:
/// deeper than the avatar's height (1.75 m) and the deepest dive here (a little over 2 m
/// under the surface) together, with the tide's whole fall and rise
/// (`rules::tide_height::TIDE_REACH` either way) to spare.
const SEA_DEPTH: f64 = 6.0;

/// How far round the place in open sea the sea is that deep, in tiles: room for three
/// seconds of swimming whichever way.
const SEA_ROOM: f64 = 3.0;

/// The level open country the walking tests start on: the first place, nearest the map's
/// corner, from which the ground is level open country for [`LEVEL_FOR`] tiles every way.
static ON_LAND: LazyLock<(f64, f64)> = LazyLock::new(|| {
  let world = meridian();

  GroundLook::new(&world).level_round(LEVEL_FOR)
});

/// The open sea the swimming tests are set down in, found likewise.
static AT_SEA: LazyLock<(f64, f64)> = LazyLock::new(|| {
  let world = meridian();

  GroundLook::new(&world).open_sea(SEA_DEPTH, SEA_ROOM)
});

/// Level open country, in tiles east and south: see [`ON_LAND`].
pub(crate) fn on_land() -> (f64, f64) {
  *ON_LAND
}

/// Open sea, in tiles east and south: see [`AT_SEA`].
pub(crate) fn at_sea() -> (f64, f64) {
  *AT_SEA
}

/// The first tile, from the west, of the row of tiles through the world's highest ground
/// whose ground the walk grid shuts all but wholly (blocked 0.9 or more): the near edge of
/// the mountains there, in tiles east and south of the map's corner.
pub(crate) fn shut_ground() -> (f64, f64) {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let row = highest_ground().1.floor() + 0.5;

  (0..world.manifest.width_tiles)
    .map(|tile| (f64::from(tile) + 0.5, row))
    .find(|(x, y)| sampler.blocked_at(*x, *y) >= 0.9)
    .expect("shut ground on the row through the highest ground")
}

/// What the finders ask of the ground, as `lookAt` in walk-starts.mjs.
pub(crate) struct GroundLook<'world> {
  /// The world looked at.
  world: &'world World,
  /// Its sampler.
  sampler: WorldSampler<'world>,
}

impl<'world> GroundLook<'world> {
  /// The ground of `world`.
  pub(crate) fn new(world: &'world World) -> Self {
    Self {
      world,
      sampler: WorldSampler::new(world).unwrap(),
    }
  }

  /// What the ground is at a place in tiles: its terrain's id.
  pub(crate) fn terrain(&self, x: f64, y: f64) -> &str {
    let index = self.sampler.terrain_at(x, y).unwrap();

    &self.world.manifest.terrains[usize::from(index)].id
  }

  /// Its height above the sea, in meters.
  pub(crate) fn meters(&self, x: f64, y: f64) -> f64 {
    (self.sampler.height_at(x, y) - self.world.manifest.sea_level)
      * self.world.manifest.tile_size_meters
  }

  /// True where none may walk.
  pub(crate) fn blocked(&self, x: f64, y: f64) -> bool {
    self.sampler.blocked_at(x, y) >= BLOCKED_FROM
  }

  /// True if every step of a way passes `ok`: from a place, along a direction for a
  /// length in tiles.
  pub(crate) fn along(
    &self,
    (x, y): (f64, f64),
    (dx, dy): (f64, f64),
    tiles: f64,
    ok: impl Fn(f64, f64) -> bool,
  ) -> bool {
    let mut t = 0.0;

    while t <= tiles {
      if !ok(x + dx * t, y + dy * t) {
        return false;
      }

      t += STEP;
    }

    true
  }

  /// Dry open country, not blocked.
  pub(crate) fn open(&self, x: f64, y: f64) -> bool {
    OPEN.contains(&self.terrain(x, y)) && self.meters(x, y) > DRY_BY && !self.blocked(x, y)
  }

  /// Every place on the map's lattice, every [`LOOK_EVERY`] tiles from half a tile in,
  /// that passes, nearest the map's corner first.
  pub(crate) fn places(&self, test: impl Fn(f64, f64) -> bool) -> Vec<(f64, f64)> {
    let manifest = &self.world.manifest;
    let mut found = Vec::new();

    for row in (0..manifest.height_tiles).step_by(LOOK_EVERY) {
      for column in (0..manifest.width_tiles).step_by(LOOK_EVERY) {
        let (x, y) = (f64::from(column) + 0.5, f64::from(row) + 0.5);

        if test(x, y) {
          found.push((x, y));
        }
      }
    }

    found.sort_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));

    found
  }

  /// A place from which the ground is level open country for `tiles` every way: east,
  /// west, north and south, on three rows a tile apart each way. `levelFor` of
  /// walk-starts.mjs looks east only; a test that walks or runs from the place, or turns
  /// the camera round it, needs the ground level whichever way it goes.
  pub(crate) fn level_round(&self, tiles: f64) -> (f64, f64) {
    self
      .places(|x, y| {
        let base = self.meters(x, y);
        let level =
          |px: f64, py: f64| self.open(px, py) && (self.meters(px, py) - base).abs() < LEVEL_WITHIN;

        [-1.0, 0.0, 1.0].iter().all(|side| {
          self.along((x - tiles, y + side), (1.0, 0.0), 2.0 * tiles, level)
            && self.along((x + side, y - tiles), (0.0, 1.0), 2.0 * tiles, level)
        })
      })
      .first()
      .copied()
      .expect("no level open country in the world")
  }

  /// A place in open sea: from it the seabed lies at least `depth` meters under the sea
  /// for `tiles` every way, nothing but water is stood on there (no bridge), and the sea
  /// is free of ice at that latitude, so neither a floe nor a thinned swell is met.
  pub(crate) fn open_sea(&self, depth: f64, tiles: f64) -> (f64, f64) {
    let collision = Collision::new(self.world, &self.sampler).unwrap();
    let sea = Sea::of(&self.world.manifest, 0.0, 0.0);
    let ts = self.world.manifest.tile_size_meters;
    let pole_to_pole = f64::from(self.world.manifest.height_tiles) * ts;
    let deep = |px: f64, py: f64| {
      self.meters(px, py) < -depth
        && ice_cover(py * ts, pole_to_pole) == 0.0
        && collision.footing_at(&self.sampler, &sea, px, py).surface == Surface::Ground
    };

    self
      .places(|x, y| {
        deep(x, y)
          && [-1.0, 0.0, 1.0].iter().all(|side| {
            self.along((x - tiles, y + side), (1.0, 0.0), 2.0 * tiles, deep)
              && self.along((x + side, y - tiles), (0.0, 1.0), 2.0 * tiles, deep)
          })
      })
      .first()
      .copied()
      .expect("no open sea in the world")
  }
}
