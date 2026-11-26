//! What stands in the avatar's way in one world. Mirrors `createCollision` in
//! `renderer/collision.js`.

use world::js_number::hypot;
use world::wrap::{nearest_wrapped_delta, wrap_index};
use world::{Bridge, World, WorldSampler};

use super::prop_colliders::PropColliders;
use crate::harbour_site::lighthouse_site;
use crate::hedge_rule::hedges_at;
use crate::mill_site::mill_site;
use crate::rules_error::RulesError;
use crate::spot::Spot;

/// Half the thickness of a field hedge as the avatar meets it, in meters. Same value as
/// `HEDGE_HALF` in collision.js; the hedge that is drawn is 1.3 m thick.
const HEDGE_HALF: f64 = 0.8;

/// How wide a windmill or a lighthouse is as the avatar meets it, as a radius in meters.
/// Same value as `MILL_RADIUS` in collision.js; the mill that is drawn is 2.3 m at the
/// foot.
const MILL_RADIUS: f64 = 2.7;

/// How close the middle of the avatar may come to a tree or boulder, in meters. Same
/// value as `SHOULDER` in collision.js.
const SHOULDER: f64 = 0.3;

/// Half the width of a bridge's deck as the avatar stands on it, in meters. Same value as
/// `DECK_HALF_WIDTH` in collision.js; the deck that is drawn is 3.8 m wide.
const DECK_HALF_WIDTH: f64 = 3.0;

/// A blocked value of this or more is ground nothing can stand on. Same value as the
/// `>= 0.5` in collision.js.
const BLOCKED_FROM: f64 = 0.5;

/// A tile's terrain is read at its middle: this far in from its corner, in tiles. Same
/// value as the `+ 0.5`s in `tilled`.
const TILE_MIDDLE: f64 = 0.5;

/// The terrain that is ploughed into fields with hedges. Same value as the `'farmland'`
/// in collision.js.
const FIELD_TERRAIN: &str = "farmland";

/// Collision checks for one world: its walkability data, landmarks, mills, lighthouses,
/// hedges, bridges, and the trees and boulders that stand on it.
///
/// Every check takes the world's sampler, which must be the one over the world this was
/// made from. All coordinates are in tiles and wrap.
#[derive(Debug, Clone, PartialEq)]
pub struct Collision {
  /// Map width, in tiles.
  pub(super) width_tiles: f64,
  /// Map height, in tiles.
  pub(super) height_tiles: f64,
  /// Side of one tile, in meters.
  pub(super) tile_meters: f64,
  /// Height of the sea, in tiles.
  pub(super) sea_level: f64,
  /// Half the thickness of a hedge, in tiles.
  hedge_half: f64,
  /// Radius of a mill or a lighthouse, in tiles.
  mill_radius: f64,
  /// How close the middle of the avatar may come to a prop, in tiles.
  shoulder: f64,
  /// Half the width of a bridge's deck, in tiles.
  pub(super) deck_half_width: f64,
  /// Landmarks the avatar cannot walk into: where each is and its radius, in tiles.
  solid: Vec<(Spot, f64)>,
  /// Where every windmill and lighthouse stands.
  mills: Vec<Spot>,
  /// The world's bridges.
  pub(super) bridges: Vec<Bridge>,
  /// Index of the field terrain, if the world has one.
  farm: Option<u8>,
  /// The solid props.
  props: PropColliders,
}

impl Collision {
  /// Works out what stands in the way in `world`. `sampler` is the sampler over it.
  ///
  /// # Errors
  ///
  /// [`RulesError::World`] when the world's props cannot be read (see
  /// [`PropColliders::new`]).
  pub fn new(world: &World, sampler: &WorldSampler<'_>) -> Result<Self, RulesError> {
    let manifest = &world.manifest;
    let mut mills = Vec::new();

    for landmark in &manifest.landmarks {
      mills.extend(mill_site(manifest, sampler, landmark));
      mills.extend(lighthouse_site(manifest, sampler, landmark));
    }

    Ok(Self {
      width_tiles: f64::from(manifest.width_tiles),
      height_tiles: f64::from(manifest.height_tiles),
      tile_meters: manifest.tile_size_meters,
      sea_level: manifest.sea_level,
      hedge_half: HEDGE_HALF / manifest.tile_size_meters,
      mill_radius: MILL_RADIUS / manifest.tile_size_meters,
      shoulder: SHOULDER / manifest.tile_size_meters,
      deck_half_width: DECK_HALF_WIDTH / manifest.tile_size_meters,
      solid: manifest
        .landmarks
        .iter()
        .filter(|landmark| landmark.collision_radius_tiles > 0.0)
        .map(|landmark| {
          (
            Spot {
              x: landmark.x,
              y: landmark.y,
            },
            landmark.collision_radius_tiles,
          )
        })
        .collect(),
      mills,
      bridges: manifest.bridges.clone(),
      farm: manifest
        .terrains
        .iter()
        .position(|terrain| terrain.id == FIELD_TERRAIN)
        .and_then(|index| u8::try_from(index).ok()),
      props: PropColliders::new(world)?,
    })
  }

  /// How far a point is from a place, in tiles, by the nearest way round the map.
  fn distance(&self, x: f64, y: f64, place: Spot) -> f64 {
    hypot(
      nearest_wrapped_delta(x, place.x, self.width_tiles),
      nearest_wrapped_delta(y, place.y, self.height_tiles),
    )
  }

  /// Whether a point is inside a hedge between two fields.
  fn in_hedge(&self, sampler: &WorldSampler<'_>, x: f64, y: f64) -> bool {
    let tilled = |tx: f64, ty: f64| {
      let terrain = sampler.terrain_at(tx + TILE_MIDDLE, ty + TILE_MIDDLE);

      terrain.is_some() && terrain == self.farm
    };
    let (tx, ty) = (x.floor(), y.floor());
    // Where a tile's hedges run, and where their gates are, is settled by the tile's own
    // number. The avatar's place is not wrapped, so a tile past the map's edge is asked
    // about as the tile it is a copy of: the hedges stop the avatar where they are drawn
    // however often it has walked round the world.
    let hedges = |column: f64, row: f64| {
      hedges_at(
        tilled,
        wrap_index(column, self.width_tiles),
        wrap_index(row, self.height_tiles),
      )
    };

    // A hedge on a tile's west or north edge also bounds the tile beyond that edge, so
    // look at this tile and at its east and south neighbours.
    (x - tx < self.hedge_half && hedges(tx, ty).west)
      || (tx + 1.0 - x < self.hedge_half && hedges(tx + 1.0, ty).west)
      || (y - ty < self.hedge_half && hedges(tx, ty).north)
      || (ty + 1.0 - y < self.hedge_half && hedges(tx, ty + 1.0).north)
  }

  /// Whether a point is shut by anything but a tree or a boulder: blocked ground, a
  /// landmark, a mill, a lighthouse or a hedge. `closed` in collision.js.
  pub(super) fn closed(&self, sampler: &WorldSampler<'_>, x: f64, y: f64) -> bool {
    sampler.blocked_at(x, y) >= BLOCKED_FROM
      || self
        .solid
        .iter()
        .any(|(place, radius)| self.distance(x, y, *place) < *radius)
      || self
        .mills
        .iter()
        .any(|mill| self.distance(x, y, *mill) < self.mill_radius)
      || self.in_hedge(sampler, x, y)
  }

  /// Whether a point is inside the trunk of a tree, a boulder or another solid prop.
  pub(super) fn in_prop(&self, x: f64, y: f64) -> bool {
    self.props.within(x, y, self.shoulder)
  }

  /// True where the avatar cannot stand. A point that is not a finite number is not
  /// blocked, as in the JavaScript.
  #[must_use]
  pub fn blocked(&self, sampler: &WorldSampler<'_>, x: f64, y: f64) -> bool {
    self.closed(sampler, x, y) || self.in_prop(x, y)
  }
}
