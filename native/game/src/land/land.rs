//! What stands in each chunk of a world.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use models::{LodChain, YardItem};
use render::{ChunkCoord, ChunkThings, ModelId, RenderError, ThingSource};
use world::World;
use world::wrap::nearest_wrapped_delta;

use super::chunk_fixtures::chunk_fixtures;
use super::chunk_props::chunk_props;
use super::found::Found;
use super::ground::Ground;
use super::landmark_site::LandmarkSite;
use super::making::Making;
use super::marker_cache::MarkerCache;
use super::model_book::ModelBook;
use super::mover::Mover;
use super::near_site::NearSite;
use super::placed_marker::PlacedMarker;
use super::standing::Standing;
use super::subject::Subject;

/// The farthest anything that belongs to a landmark stands from the landmark's own
/// place, in metres. A citadel's wall towers are 85 m from its middle (half of 130 by
/// 110 m); a building may be moved 24 m; a harbour's shore is looked for out to 6 tiles
/// and its pier runs 16 m on, with the lighthouse 13 m along the shore: under 110 m.
/// Twice the largest is taken, and a test holds every landmark of the world to it.
pub const SITE_REACH: f64 = 200.0;

/// How far from the ground a landmark has taken the world's own props (trees, rocks,
/// bushes) are left out, in metres: a broadleaf's crown reaches about 4 m from its
/// trunk, and a building's ground is already kept 1.5 m round its walls.
pub const PROP_CLEAR: f64 = 2.5;

/// Everything that stands on one world's land, answered chunk by chunk as the renderer's
/// builder threads ask: the props of the world's prop records, every landmark as a
/// settlement or a monument at true scale with its mill, harbour and lighthouse, and the
/// hedges, signposts and bridges the rules place.
///
/// It is the one source of what stands where: collision reads the same things (each
/// model's own `colliders`), asks [`Land::built_on`] where a settlement has taken the
/// ground, and the frame asks [`Land::movers_near`] for the parts that turn.
pub struct Land {
  /// The world.
  world: Arc<World>,
  /// Every model, built as it is first needed.
  book: ModelBook,
  /// What stands for each landmark of the manifest, fitted to its ground the first time
  /// it is asked for, or why it could not be.
  sites: Vec<OnceLock<Result<Arc<LandmarkSite>, String>>>,
  /// Every marked point of each landmark's standing things, worked out once and kept.
  markers: MarkerCache,
}

impl Land {
  /// The land of `world`, its models built at `quality` (1 is the stock triangle budget).
  #[must_use]
  pub fn new(world: Arc<World>, quality: f64) -> Self {
    let sites = world
      .manifest
      .landmarks
      .iter()
      .map(|_| OnceLock::new())
      .collect();
    Self {
      world,
      book: ModelBook::new(quality),
      sites,
      markers: MarkerCache::new(),
    }
  }

  /// The models the land is drawn from.
  #[must_use]
  pub fn book(&self) -> &ModelBook {
    &self.book
  }

  /// The world whose land this is.
  #[must_use]
  pub fn world(&self) -> &World {
    &self.world
  }

  /// What stands for the landmark at `index` of the manifest's list, fitted to its
  /// ground: the same answer every time and every run.
  ///
  /// # Errors
  ///
  /// [`RenderError::Things`] for an index past the list's end or a landmark that could
  /// not be laid out, saying why.
  pub fn site(&self, index: usize) -> Result<Arc<LandmarkSite>, RenderError> {
    let (Some(cell), Some(landmark)) = (
      self.sites.get(index),
      self.world.manifest.landmarks.get(index),
    ) else {
      return Err(RenderError::Things(format!(
        "landmark {index} was asked for, expected one of the world's {}",
        self.sites.len()
      )));
    };

    cell
      .get_or_init(|| {
        let ground = Ground::new(&self.world).map_err(|error| error.to_string())?;

        LandmarkSite::of(&self.world, &ground, index, landmark)
          .map(Arc::new)
          .map_err(|error| error.to_string())
      })
      .clone()
      .map_err(RenderError::Things)
  }

  /// Every landmark with anything that may stand within `reach` metres of the place
  /// (`x`, `z`), in metres on the map, each as its copy nearest that place.
  ///
  /// # Errors
  ///
  /// As [`Land::site`].
  pub fn sites_near(&self, x: f64, z: f64, reach: f64) -> Result<Vec<NearSite>, RenderError> {
    self
      .sites_near_by(x, z, reach, Making::Build)
      .map(|found| found.items)
  }

  /// The landmark at `index` laid out, as [`Land::site`] gives it, if it has been laid out
  /// already; `None` if not, and nothing is laid out.
  #[must_use]
  pub fn site_built(&self, index: usize) -> Option<Arc<LandmarkSite>> {
    self.sites.get(index)?.get()?.as_ref().ok().cloned()
  }

  /// As [`Land::sites_near`], laying out a landmark not yet laid out only if `making`
  /// lets it; with [`Making::OnlyBuilt`] those are left out and the answer is not whole.
  ///
  /// # Errors
  ///
  /// As [`Land::site`].
  pub fn sites_near_by(
    &self,
    x: f64,
    z: f64,
    reach: f64,
    making: Making,
  ) -> Result<Found<Vec<NearSite>>, RenderError> {
    let manifest = &self.world.manifest;
    let tile = manifest.tile_size_meters;
    let (width, depth) = (
      f64::from(manifest.width_tiles) * tile,
      f64::from(manifest.height_tiles) * tile,
    );
    let mut near = Vec::new();
    let mut whole = true;

    for (index, landmark) in manifest.landmarks.iter().enumerate() {
      let (own_x, own_z) = (landmark.x * tile, landmark.y * tile);
      let east = nearest_wrapped_delta(own_x, x, width);
      let south = nearest_wrapped_delta(own_z, z, depth);

      if east.hypot(south) <= reach + SITE_REACH {
        let site = match making {
          Making::Build => Some(self.site(index)?),
          Making::OnlyBuilt => self.site_built(index),
        };
        let Some(site) = site else {
          whole = false;
          continue;
        };

        near.push(NearSite {
          site,
          shift: (x + east - own_x, z + south - own_z),
        });
      }
    }

    Ok(Found { items: near, whole })
  }

  /// True when the place (`x_tiles`, `y_tiles`) is on ground a landmark has built on, or
  /// within `margin_meters` of it: under a building or the ground kept round it, before
  /// a door, on a paved way, under a wall or anything else a settlement stands there.
  /// The props ask with [`PROP_CLEAR`], so no tree grows through a roof; collision and
  /// whatever else scatters things on the ground ask here too.
  ///
  /// # Errors
  ///
  /// As [`Land::site`].
  pub fn built_on(
    &self,
    x_tiles: f64,
    y_tiles: f64,
    margin_meters: f64,
  ) -> Result<bool, RenderError> {
    self.built_on_by(x_tiles, y_tiles, margin_meters, Making::Build)
  }

  /// As [`Land::built_on`], laying out a landmark not yet laid out only if `making` lets
  /// it; with [`Making::OnlyBuilt`] those are left out and the answer is then not whole.
  ///
  /// # Errors
  ///
  /// As [`Land::site`].
  pub fn built_on_by(
    &self,
    x_tiles: f64,
    y_tiles: f64,
    margin_meters: f64,
    making: Making,
  ) -> Result<bool, RenderError> {
    let tile = self.world.manifest.tile_size_meters;
    let (x, z) = (x_tiles * tile, y_tiles * tile);

    Ok(
      self
        .sites_near_by(x, z, margin_meters, making)?
        .items
        .iter()
        .any(|near| near.built_on(x, z, margin_meters)),
    )
  }

  /// Every moving part (a door leaf, a mill's sails, a lighthouse's lamp) of what stands
  /// within `reach_meters` of the place (`x_tiles`, `y_tiles`), each with the part alone
  /// as a model, where its building stands, its pivot, its axis and how it moves. The
  /// models of the buildings concerned are built if they have not been.
  ///
  /// # Errors
  ///
  /// As [`Land::site`].
  pub fn movers_near(
    &self,
    x_tiles: f64,
    y_tiles: f64,
    reach_meters: f64,
  ) -> Result<Vec<Mover>, RenderError> {
    self
      .movers_near_by(x_tiles, y_tiles, reach_meters, Making::Build)
      .map(|found| found.items)
  }

  /// As [`Land::movers_near`], building what is missing only if `making` lets it.
  ///
  /// # Errors
  ///
  /// As [`Land::site`].
  pub fn movers_near_by(
    &self,
    x_tiles: f64,
    y_tiles: f64,
    reach_meters: f64,
    making: Making,
  ) -> Result<Found<Vec<Mover>>, RenderError> {
    let tile = self.world.manifest.tile_size_meters;
    let (x, z) = (x_tiles * tile, y_tiles * tile);
    let near = self.sites_near_by(x, z, reach_meters, making)?;
    let mut movers = Vec::new();
    let mut whole = near.whole;

    for near in near.items {
      let found = Mover::of_site(&near.site, &self.book, near.shift, making);

      whole &= found.whole;
      movers.extend(
        found
          .items
          .into_iter()
          .filter(|mover| (mover.place[0] - x).hypot(mover.place[2] - z) <= reach_meters),
      );
    }

    Ok(Found {
      items: movers,
      whole,
    })
  }

  /// Every marked point (a light, a chimney's top, a way in, a bed, a post) of what
  /// stands within `reach_meters` of the place (`x_tiles`, `y_tiles`), where it is on
  /// the map: what chimney smoke, point lights and people sent indoors are hung on.
  ///
  /// # Errors
  ///
  /// As [`Land::site`].
  pub fn markers_near(
    &self,
    x_tiles: f64,
    y_tiles: f64,
    reach_meters: f64,
  ) -> Result<Vec<PlacedMarker>, RenderError> {
    self
      .markers_near_by(x_tiles, y_tiles, reach_meters, Making::Build)
      .map(|found| found.items)
  }

  /// As [`Land::markers_near`], building what is missing only if `making` lets it.
  ///
  /// # Errors
  ///
  /// As [`Land::site`].
  pub fn markers_near_by(
    &self,
    x_tiles: f64,
    y_tiles: f64,
    reach_meters: f64,
    making: Making,
  ) -> Result<Found<Vec<PlacedMarker>>, RenderError> {
    let tile = self.world.manifest.tile_size_meters;
    let (x, z) = (x_tiles * tile, y_tiles * tile);
    let near = self.sites_near_by(x, z, reach_meters, making)?;
    let mut markers = Vec::new();
    let mut whole = near.whole;

    for near in near.items {
      let (found, all) = self
        .markers
        .of_site(&near.site, &self.book, near.shift, making);

      whole &= all;
      markers.extend(
        found
          .into_iter()
          .filter(|marker| (marker.at[0] - x).hypot(marker.at[2] - z) <= reach_meters),
      );
    }

    Ok(Found {
      items: markers,
      whole,
    })
  }
}

impl ThingSource for Land {
  fn built_on(&self, east_meters: f64, south_meters: f64) -> Result<bool, RenderError> {
    let tile = self.world.manifest.tile_size_meters;

    // Exactly the ground a settlement has taken: grass may grow right up to a wall.
    Land::built_on(self, east_meters / tile, south_meters / tile, 0.0)
  }

  fn chunk(&self, chunk: ChunkCoord) -> Result<ChunkThings, RenderError> {
    let manifest = &self.world.manifest;
    let span = f64::from(manifest.chunk_tiles) * manifest.tile_size_meters;
    let corner = (f64::from(chunk.cx) * span, f64::from(chunk.cy) * span);
    let middle = (corner.0 + span / 2.0, corner.1 + span / 2.0);
    // Everything of a landmark whose reach touches the chunk: the chunk's corners are
    // 0.71 of its side from its middle.
    let near = self.sites_near(middle.0, middle.1, span * std::f64::consts::FRAC_1_SQRT_2)?;
    let built = |x: f64, z: f64| near.iter().any(|site| site.built_on(x, z, PROP_CLEAR));
    let ChunkThings { mut things, models } = chunk_props(&self.world, &self.book, chunk, &built)?;
    let mut models: BTreeMap<ModelId, Arc<LodChain>> = models.into_iter().collect();
    let inside = |stood: &Standing, shift: (f64, f64)| {
      let (x, z) = (stood.x + shift.0 - corner.0, stood.z + shift.1 - corner.1);

      (0.0..span).contains(&x) && (0.0..span).contains(&z)
    };
    let mut stand = |stood: &Standing, shift: (f64, f64)| {
      if let Some((thing, id, chain)) =
        stood.placed(&self.book, (corner.0 - shift.0, corner.1 - shift.1))
      {
        things.push(thing);
        models.entry(id).or_insert(chain);
      }
    };

    // A settlement that straddles chunks is split thing by thing: each stands in the
    // one chunk its own origin is in, so no chunk draws another's and none is left out.
    for site in &near {
      for stood in site
        .site
        .standings
        .iter()
        .filter(|stood| inside(stood, site.shift))
      {
        stand(stood, site.shift);
      }
    }

    // A hedge of a field that a settlement has since been built over is not grown
    // through its houses and its wall.
    for stood in &chunk_fixtures(&self.world, chunk)? {
      let hedge = matches!(stood.subject, Subject::Yard(YardItem::Hedge { .. }));

      if !(hedge && built(stood.x, stood.z)) {
        stand(stood, (0.0, 0.0));
      }
    }

    Ok(ChunkThings {
      things,
      models: models.into_iter().collect(),
    })
  }
}
