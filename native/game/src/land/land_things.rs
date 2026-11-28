//! What the renderer's builder threads ask [`Land`] for, chunk by chunk: the things that
//! stand in a chunk and the models they are drawn with.

use std::collections::BTreeMap;
use std::sync::Arc;

use models::{LodChain, YardItem};
use render::{ChunkCoord, ChunkThings, ModelId, RenderError, ThingSource};

use super::chunk_fixtures::chunk_fixtures;
use super::chunk_props::chunk_props;
use super::land::{Land, PROP_CLEAR};
use super::standing::Standing;
use super::subject::Subject;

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

    // The parts of those buildings that turn (doors, sails, lamps) are models of their
    // own, built here on the builder's thread so that a frame finds them ready. A frame
    // that built one itself took 50 ms over it.
    for site in &near {
      for stood in site
        .site
        .standings
        .iter()
        .filter(|stood| inside(stood, site.shift))
      {
        stood.subject.build_parts(&self.book);
      }
    }

    // Every marked point of those things (a light, a chimney's top, a way in, a bed, a
    // post) is worked out here too, with the rest of the chunk: a frame only reads them,
    // and working a whole town's out on the frame's own thread stalled it for 297 ms the
    // first time the avatar walked into a town.
    for site in &near {
      for (standing, stood) in site.site.standings.iter().enumerate() {
        if inside(stood, site.shift) {
          self
            .markers
            .keep(site.site.index, standing, stood, &self.book);
        }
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
