//! The smoke rising from the chimneys near the camera.

use std::sync::Arc;

use models::MarkerKind;
use render::{Camera, SceneSmoke, SmokePuff};
use rules::chunk_fixture_sites::smoke_strength;
use rules::interiors::furnishing::Point;
use rules::interiors::hours::abed;
use rules::interiors::smoke_puffs::{PUFFS, puff_at, smoke_opacity};
use rules::weather::DOWNWIND;
use world::wrap::nearest_wrapped_delta;

use crate::game_error::GameError;
use crate::land::{Land, Making};

/// How far the camera moves before the chimneys round it are listed again, in meters: a
/// few seconds' flight, so listing them is never a frame's work twice running.
const LISTED_AGAIN_AFTER: f64 = 60.0;

/// One chimney's top, and which of its settlement's chimneys it is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Chimney {
  /// The top, in meters east, above mean sea level and south.
  top: Point,
  /// Which of its settlement's chimneys it is, from 0, in the order the settlement's
  /// buildings list them: neighbouring chimneys send up their puffs out of step
  /// (`rules::interiors::smoke_puffs::puff_at`).
  order: f64,
}

/// The smoke of the chimneys near the camera: every chimney top the land's buildings mark
/// (`MarkerKind::Smoke`) within the reach of the view, each sending up its puffs as the
/// browser version's chimneys do (`interiors/smoke.js`), bending downwind and as thick as
/// the hour's fires make it (`smoke_strength` of how many are abed).
pub struct ChimneySmoke {
  /// What stands on the land, or `None` on bare ground, where nothing smokes.
  land: Option<Arc<Land>>,
  /// The chimneys listed last, round where the camera was then.
  chimneys: Vec<Chimney>,
  /// Where the chimneys were last listed round, in meters east and south, and how far
  /// out; `None` before the first listing.
  listed: Option<(f64, f64, f64)>,
  /// The puffs of this frame.
  puffs: Vec<SmokePuff>,
  /// How solid a puff is this frame, 0–1.
  opacity: f64,
}

impl ChimneySmoke {
  /// The smoke of the chimneys of `land`; none on bare ground.
  #[must_use]
  pub fn new(land: Option<Arc<Land>>) -> Self {
    Self {
      land,
      chimneys: Vec::new(),
      listed: None,
      puffs: Vec::new(),
      opacity: 0.0,
    }
  }

  /// Moves the smoke on for `camera` on a map `map_meters` wide and deep, seeing `reach`
  /// meters, when the weather's clock stands at `seconds`,
  /// the wind blows `wind` hard (0–1) and it is `hour` o'clock. The chimneys are listed
  /// again once the camera has moved [`LISTED_AGAIN_AFTER`] from where they were listed, or
  /// sees further than they were listed for.
  ///
  /// # Errors
  ///
  /// [`GameError::Render`] when a settlement cannot be fitted to its ground.
  pub fn step(
    &mut self,
    camera: &Camera,
    map_meters: (f64, f64),
    reach: f64,
    seconds: f64,
    wind: f64,
    hour: f64,
  ) -> Result<(), GameError> {
    let Some(land) = &self.land else {
      return Ok(());
    };
    let (width, depth) = map_meters;
    let (east, south) = (camera.east_meters, camera.south_meters);
    let stale = self.listed.is_none_or(|(x, z, listed_reach)| {
      nearest_wrapped_delta(east, x, width).hypot(nearest_wrapped_delta(south, z, depth))
        > LISTED_AGAIN_AFTER
        || reach > listed_reach
    });

    if stale {
      let tile = land.world().manifest.tile_size_meters;
      let wide = reach + LISTED_AGAIN_AFTER;
      let mut chimneys = Vec::new();
      let mut last_landmark = None;
      let mut order = 0.0;

      // Only chimneys the chunk builder's threads have built: the rest are listed once a
      // frame finds them built.
      let found = land.markers_near_by(east / tile, south / tile, wide, Making::OnlyBuilt)?;

      for marker in found.items {
        if marker.kind == MarkerKind::Smoke {
          if last_landmark != Some(marker.landmark) {
            last_landmark = Some(marker.landmark);
            order = 0.0;
          }

          let [x, y, z] = marker.at;

          chimneys.push(Chimney {
            top: Point::new(x, y, z),
            order,
          });
          order += 1.0;
        }
      }

      self.chimneys = chimneys;
      self.listed = found.whole.then_some((east, south, wide));
    }

    self.opacity = smoke_opacity(smoke_strength(abed(hour)));
    self.puffs.clear();

    for chimney in &self.chimneys {
      for puff in 0..PUFFS {
        let shown = puff_at(
          chimney.top,
          chimney.order,
          f64::from(puff),
          seconds,
          wind,
          (DOWNWIND.x, DOWNWIND.z),
        );

        self.puffs.push(SmokePuff {
          at: [shown.at.x, shown.at.y, shown.at.z],
          size: shown.size,
        });
      }
    }

    Ok(())
  }

  /// The smoke as the last step left it, for the frame to draw, with `hearths` rising from
  /// the fires inside the rooms near the camera.
  #[must_use]
  pub fn scene<'frame>(&'frame self, hearths: &'frame [SmokePuff]) -> SceneSmoke<'frame> {
    SceneSmoke {
      puffs: &self.puffs,
      hearths,
      opacity: self.opacity,
    }
  }
}
