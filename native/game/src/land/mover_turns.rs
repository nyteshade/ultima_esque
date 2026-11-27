//! The parts of the land that turn, as each frame draws them.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use models::Motion;
use render::{Camera, Gpu, LooseThing, ModelId, Scene, SceneAir};
use rules::chunk_fixture_sites::{SAILS_START_SPREAD, sails_turned};
use rules::harbour_fittings::beam_sweep;
use rules::models::lamp_glow::lamp_glow;
use world::js_number::TWO_POW_32;
use world::rng::hash_ints;

use super::land::Land;
use super::making::Making;
use super::mover::{Mover, MoverKey};
use crate::game_error::GameError;

/// How far the camera moves before the movers round it are listed again, in metres: an
/// eighth of a 320 m chunk, a few seconds' walk, so listing them is never a frame's work
/// twice running.
const LISTED_AGAIN_AFTER: f64 = 40.0;

/// How far off a door is drawn as a part of its own, in metres. A building's far level
/// of detail, which has its doors built into its walls, begins at 120 m
/// (`models::Lod::Far`); half as far again covers a view that keeps its levels longer.
const DOORS_WITHIN: f64 = 180.0;

/// The farthest sails and lamps are listed from, in metres: the reach of the clearest
/// air's haze, past which nothing is drawn at all.
const FARTHEST_LISTED: f64 = 4_000.0;

/// Salt that makes the hash sails start from differ from every other use of the hash.
/// Any fixed number serves.
const SAILS_SALT: i32 = 7_411;

/// The parts of the land that turn (doors, sails, lamps), listed round the camera and
/// handed to each frame as loose things. A window, a screenshot and a bench all draw
/// them through [`MoverTurns::loose`], so the same moment gives the same picture in each.
pub struct MoverTurns {
  /// The land, or `None` where nothing stands on the ground.
  land: Option<Arc<Land>>,
  /// The movers round where the camera last was when they were listed.
  movers: Vec<Mover>,
  /// Where that was, in metres east and south.
  listed_at: Option<(f64, f64)>,
  /// The models already handed to the scene.
  handed: BTreeSet<ModelId>,
  /// How far open each door that is not shut stands, 0–1 of its swing.
  doors: BTreeMap<MoverKey, f64>,
}

/// A number a hash is turned into to index by: a hash is 32 bits and wraps to a signed
/// one as JavaScript's `| 0` does.
fn hashable(value: usize) -> i32 {
  i32::try_from(value % (i32::MAX as usize)).unwrap_or(0)
}

impl MoverTurns {
  /// The movers of `land`; with no land there are none.
  #[must_use]
  pub fn new(land: Option<Arc<Land>>) -> Self {
    Self {
      land,
      movers: Vec::new(),
      listed_at: None,
      handed: BTreeSet::new(),
      doors: BTreeMap::new(),
    }
  }

  /// The movers listed round the camera when a frame was last drawn: a door among them
  /// is one whose `motion` is `Motion::Door`, and its `key` is what
  /// [`MoverTurns::open_door`] takes.
  #[must_use]
  pub fn movers(&self) -> &[Mover] {
    &self.movers
  }

  /// Sets how far open a door stands from now on: 0 shut, 1 swung as wide as it goes.
  pub fn open_door(&mut self, door: MoverKey, share: f64) {
    if share > 0.0 {
      self.doors.insert(door, share.min(1.0));
    } else {
      self.doors.remove(&door);
    }
  }

  /// How far a mover is turned from its resting place at `seconds` of the frame's time.
  fn angle(&self, mover: &Mover, seconds: f64, air: &SceneAir) -> f64 {
    match mover.motion {
      Motion::Door { swing } => self.doors.get(&mover.key).copied().unwrap_or(0.0) * swing,
      Motion::Sails => {
        // Each mill is as far round at the start as its own place makes it, where the
        // browser version drew a number when the chunk was first seen.
        let start = f64::from(hash_ints(&[
          hashable(mover.key.landmark),
          hashable(mover.key.standing),
          SAILS_SALT,
        ]))
          / TWO_POW_32
          * SAILS_START_SPREAD;

        sails_turned(start, seconds, air.wind)
      }
      Motion::Lamp => beam_sweep(lamp_glow(air.daylight.day), seconds).turn,
    }
  }

  /// The loose things of one frame: every door within [`DOORS_WITHIN`] of the camera and
  /// every mill's sails and lighthouse's lamp within sight, each turned as far as the
  /// frame's time (`seconds`) and the wind and light of `air` say. Each part's model is
  /// handed to `scene` the first time it is drawn.
  ///
  /// # Errors
  ///
  /// [`GameError::Render`] if a landmark could not be laid out or the GPU refused a
  /// model.
  pub fn loose(
    &mut self,
    gpu: &Gpu,
    scene: &mut Scene,
    camera: &Camera,
    seconds: f64,
    air: &SceneAir,
  ) -> Result<Vec<LooseThing>, GameError> {
    let Some(land) = &self.land else {
      return Ok(Vec::new());
    };
    let at = (camera.east_meters, camera.south_meters);
    let sight = air.view_distance_meters.min(FARTHEST_LISTED);
    let stale = self
      .listed_at
      .is_none_or(|listed| (listed.0 - at.0).hypot(listed.1 - at.1) > LISTED_AGAIN_AFTER);

    if stale {
      let tile = land.world().manifest.tile_size_meters;

      // Only the parts of buildings the chunk builder's threads have built: the rest are
      // listed once a frame finds them built.
      let found = land.movers_near_by(
        at.0 / tile,
        at.1 / tile,
        sight + LISTED_AGAIN_AFTER,
        Making::OnlyBuilt,
      )?;

      self.movers = found.items;
      self.listed_at = found.whole.then_some(at);
    }

    let mut loose = Vec::new();

    for mover in &self.movers {
      let away = (mover.place[0] - at.0).hypot(mover.place[2] - at.1);
      let within = match mover.motion {
        Motion::Door { .. } => DOORS_WITHIN,
        Motion::Sails | Motion::Lamp => sight,
      };

      if away > within {
        continue;
      }

      if self.handed.insert(mover.model) {
        scene.add_model(gpu, mover.model, &mover.chain)?;
      }

      loose.push(mover.loose(self.angle(mover, seconds, air)));
    }

    Ok(loose)
  }
}
