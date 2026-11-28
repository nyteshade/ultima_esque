//! What the rules stand in one chunk besides its landmarks: the hedges round its
//! fields, the signposts at its road forks and the decks of its bridges.

use models::{Monument, YardItem};
use render::{ChunkCoord, RenderError};
use rules::chunk_fixture_sites::bridge_sites;
use rules::hedge_runs::hedge_runs;
use rules::signpost_sites::signpost_sites;
use world::World;

use super::built::BridgeDeck;
use super::ground::Ground;
use super::standing::Standing;
use super::subject::Subject;

/// The hedges, signposts and bridge decks of `chunk`, each where its rule puts it, in
/// metres on the map.
///
/// A hedge is laid along its ground: the rule gives each stretch one height at its
/// middle, and a 10 m stretch laid level on a slope would bury one end and float the
/// other. The rule's own height is kept: each stretch is drawn from the model built for
/// its height, rounded to the nearest quarter metre, so the rule's 1.5 to 2.5 m is five
/// models shared by every stretch, and no model is stretched.
///
/// # Errors
///
/// [`RenderError::World`] when the world's grids are not the size its manifest says.
pub(super) fn chunk_fixtures(
  world: &World,
  chunk: ChunkCoord,
) -> Result<Vec<Standing>, RenderError> {
  let manifest = &world.manifest;
  let ground = Ground::new(world)?;
  let sampler = ground.sampler();
  let tile = manifest.tile_size_meters;
  let span = f64::from(manifest.chunk_tiles) * tile;
  let corner = (f64::from(chunk.cx) * span, f64::from(chunk.cy) * span);
  // A chunk's row and column are far below 2^31.
  let (cx, cy) = (
    i32::try_from(chunk.cx).unwrap_or(i32::MAX),
    i32::try_from(chunk.cy).unwrap_or(i32::MAX),
  );
  let mut standings = Vec::new();

  for run in hedge_runs(manifest, sampler, cx, cy) {
    let (x, z) = (corner.0 + run.x, corner.1 + run.z);
    let (along, _) = ground.slopes(x, z, run.turn, run.length / 2.0, 0.0);
    // The rule's own height is the ground's at the middle, less what it sinks the
    // hedge by: kept, and the hedge tipped about it.
    standings.push(Standing {
      lean: (along, 0.0),
      tint: [run.shade; 3],
      ..Standing::upright(
        Subject::Yard(YardItem::field_hedge(run.length, run.thick, run.tall)),
        x,
        run.y,
        z,
        run.turn,
      )
    });
  }

  for post in signpost_sites(manifest, sampler, cx, cy) {
    let mut ways = [None; 4];

    for (way, heading) in ways.iter_mut().zip(&post.ways) {
      *way = Some(*heading);
    }

    standings.push(Standing::upright(
      Subject::Monument(Monument::Signpost { ways }),
      corner.0 + post.x,
      post.y,
      corner.1 + post.z,
      0.0,
    ));
  }

  for bridge in bridge_sites(manifest, cx, cy) {
    standings.push(Standing::upright(
      Subject::Bridge(BridgeDeck { tile }),
      corner.0 + bridge.place.x,
      bridge.place.y,
      corner.1 + bridge.place.z,
      bridge.turn,
    ));
  }

  Ok(standings)
}
