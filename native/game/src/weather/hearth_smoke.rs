//! The smoke rising from the hearths near the camera.

use std::sync::Arc;

use models::MarkerKind;
use render::{Camera, SmokePuff};
use rules::interiors::furnishing::Point;
use rules::interiors::smoke_puffs::{PUFFS, puff_at};
use rules::weather::DOWNWIND;
use world::wrap::nearest_wrapped_delta;

use crate::game_error::GameError;
use crate::land::{Land, Making, Subject};

/// How far from the camera a hearth's smoke is drawn, in meters: a room's width or two, so
/// that the smoke of the room the camera stands in and of the next room along is drawn, and
/// a whole town's hearths are not.
const HEARTH_REACH: f64 = 30.0;

/// How far the camera moves before the hearths round it are listed again, in meters: a few
/// steps across a room, so listing them is never a frame's work twice running.
const LISTED_AGAIN_AFTER: f64 = 6.0;

/// A flame this strong or stronger, as three.js counts a light, is a fire on a hearth (13 in
/// the models); a weaker one is a candle's (1.6), a sconce's (5) or a brazier's (6), which
/// give no smoke worth drawing. Same value as `FIRE_FROM_POWER` in `lights/listed_lights.rs`.
const FIRE_FROM_POWER: f64 = 8.0;

/// One hearth's fire, and which of the hearths listed it is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hearth {
  /// Where the flame burns, in meters east, above mean sea level and south: the point the
  /// model marks its light at, a little above the fire bed and in front of the jambs.
  flame: Point,
  /// Which of the hearths listed it is, from 0: neighbouring hearths send up their puffs out
  /// of step (`rules::interiors::smoke_puffs::puff_at`).
  order: f64,
}

/// The smoke of the hearths near the camera: every fire a building marks
/// (`MarkerKind::Light` of power [`FIRE_FROM_POWER`] or more) within [`HEARTH_REACH`], each
/// sending up its puffs from the flame as a chimney does (`interiors/smoke.js`), bending
/// downwind. How thick the smoke is drawn is the chimneys' own rule
/// (`rules::interiors::smoke_puffs::smoke_opacity` of the hour's fires), which the frame
/// applies to both.
///
/// Only a building's lights are taken: a street lamp, a cresset and a waystone are marked
/// the same way and burn as brightly, and none of them smokes. A puff that rises past the
/// room's ceiling is hidden by it, so the smoke is seen going up the flue rather than
/// through the roof.
pub struct HearthSmoke {
  /// What stands on the land, or `None` on bare ground, where nothing burns.
  land: Option<Arc<Land>>,
  /// The hearths listed last, round where the camera was then.
  hearths: Vec<Hearth>,
  /// Where the hearths were last listed round, in meters east and south; `None` before the
  /// first listing.
  listed: Option<(f64, f64)>,
  /// The puffs of this frame.
  puffs: Vec<SmokePuff>,
}

impl HearthSmoke {
  /// The smoke of the hearths of `land`; none on bare ground.
  #[must_use]
  pub fn new(land: Option<Arc<Land>>) -> Self {
    Self {
      land,
      hearths: Vec::new(),
      listed: None,
      puffs: Vec::new(),
    }
  }

  /// Moves the smoke on for `camera` on a map `map_meters` wide and deep, when the weather's
  /// clock stands at `seconds` and the wind blows `wind` hard (0–1). The hearths are listed
  /// again once the camera has moved [`LISTED_AGAIN_AFTER`] from where they were listed.
  ///
  /// How solid the smoke is drawn is not this step's: the chimneys' smoke and the hearths'
  /// are drawn together, as thick as the hour's fires make them
  /// (`rules::interiors::smoke_puffs::smoke_opacity`), and the frame asks the chimneys for
  /// that.
  ///
  /// Only hearths the chunk builder's threads have built are listed: the rest are listed
  /// once a frame finds them built, and until then no smoke shows.
  ///
  /// # Errors
  ///
  /// [`GameError::Render`] when a settlement cannot be fitted to its ground.
  pub fn step(
    &mut self,
    camera: &Camera,
    map_meters: (f64, f64),
    seconds: f64,
    wind: f64,
  ) -> Result<(), GameError> {
    let Some(land) = &self.land else {
      return Ok(());
    };
    let (width, depth) = map_meters;
    let (east, south) = (camera.east_meters, camera.south_meters);
    let stale = self.listed.is_none_or(|(x, z)| {
      nearest_wrapped_delta(east, x, width).hypot(nearest_wrapped_delta(south, z, depth))
        > LISTED_AGAIN_AFTER
    });

    if stale {
      let tile = land.world().manifest.tile_size_meters;
      // Asked for a little wider than the reach, so that a hearth just outside it is listed
      // too and does not appear only once the camera has moved on.
      let wide = HEARTH_REACH + LISTED_AGAIN_AFTER;
      let found = land.markers_near_by(east / tile, south / tile, wide, Making::OnlyBuilt)?;
      let sites = land.sites_near_by(east, south, wide, Making::OnlyBuilt)?;
      let mut hearths = Vec::new();
      let mut order = 0.0;

      for marker in found.items {
        let MarkerKind::Light { power, .. } = marker.kind else {
          continue;
        };

        if power < FIRE_FROM_POWER {
          continue;
        }

        let [x, y, z] = marker.at;

        if (x - east).hypot(z - south) > HEARTH_REACH {
          continue;
        }

        // A light a building carries is a fire in a room; one a yard thing or a monument
        // carries is a lamp out of doors, which gives no smoke.
        let indoors = sites.items.iter().any(|near| {
          near.site.index == marker.landmark
            && matches!(
              near
                .site
                .standings
                .get(marker.standing)
                .map(|stood| &stood.subject),
              Some(Subject::Building { .. })
            )
        });

        if !indoors {
          continue;
        }

        hearths.push(Hearth {
          flame: Point::new(x, y, z),
          order,
        });
        order += 1.0;
      }

      self.hearths = hearths;
      self.listed = (found.whole && sites.whole).then_some((east, south));
    }

    self.puffs.clear();

    for hearth in &self.hearths {
      for puff in 0..PUFFS {
        let shown = puff_at(
          hearth.flame,
          hearth.order,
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

  /// The puffs as the last step left them, for the frame to draw with the chimneys' own
  /// (`ChimneySmoke::scene`).
  #[must_use]
  pub fn puffs(&self) -> &[SmokePuff] {
    &self.puffs
  }
}
