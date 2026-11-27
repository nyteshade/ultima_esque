//! The buildings and the doors near the avatar.

use std::sync::Arc;

use models::{BuildingPlan, Collider, Motion, Vec3};
use world::js_number::hypot;

use crate::game_error::GameError;
use crate::land::{Land, Making, Mover, MoverKey, Subject};

/// How far the avatar moves before the buildings round it are listed again, in meters:
/// a few seconds' walk, so listing them is never a frame's work twice running.
const LISTED_AGAIN_AFTER: f64 = 20.0;

/// How far from the avatar a building's middle may be and still be listed, in meters,
/// beyond [`LISTED_AGAIN_AFTER`]: the half diagonal of the largest building there is (a
/// citadel's hall, under 40 m across) and the reach a door opens from.
const LISTED_WITHIN: f64 = 40.0;

/// One building near the avatar: its plan and where it stands on the copy of the map
/// the avatar is on.
#[derive(Debug, Clone)]
pub struct NearBuilding {
  /// The plan it is built from, inside and out.
  pub plan: Arc<BuildingPlan>,
  /// Where its middle is: meters east, above the sea (its own ground) and south.
  pub place: [f64; 3],
  /// How it is turned about the vertical, in radians.
  pub turn: f64,
}

impl NearBuilding {
  /// A place on the map, in meters east and south, in the building's own space.
  #[must_use]
  pub fn local(&self, east: f64, south: f64) -> Vec3 {
    Vec3::new(east - self.place[0], 0.0, south - self.place[2]).turned_y(-self.turn)
  }

  /// The storey whose floor someone with their feet `feet` meters above the sea stands
  /// on or just above: the highest whose floor is no higher than `step` above them.
  /// `None` below the ground floor.
  #[must_use]
  pub fn storey_at(&self, feet: f64, step: f64) -> Option<usize> {
    (0..self.plan.storeys.len())
      .rev()
      .find(|storey| self.place[1] + self.plan.floor_level(*storey) <= feet + step)
  }

  /// The storey whose rooms someone stands in, at `east` and `south` meters on the map
  /// with their feet `feet` meters above the sea, if they are inside the building's
  /// walls, on a floor they can step up onto by `step` and below its ceiling: the one
  /// test of being indoors that the camera and the sound both ask.
  #[must_use]
  pub fn storey_inside(&self, east: f64, south: f64, feet: f64, step: f64) -> Option<usize> {
    let plan = &self.plan;
    let storey = self.storey_at(feet, step)?;
    let local = self.local(east, south);
    let (west, inner_east, north, inner_south) = plan.interior(storey);
    let within = if plan.footprint.is_round() {
      hypot(local.x, local.z) < inner_east
    } else {
      local.x > west && local.x < inner_east && local.z > north && local.z < inner_south
    };
    let floor = self.place[1] + plan.floor_level(storey);

    // Above this storey's ceiling is another floor, or the roof: not in this room.
    (within && feet <= floor + plan.headroom(storey)).then_some(storey)
  }
}

/// One door leaf near the avatar: which it is, and the space it fills while it is shut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearDoor {
  /// Which door of the land.
  pub key: MoverKey,
  /// The box round the shut leaf, on the map: meters east and south, and above the sea.
  pub leaf: Collider,
}

/// The buildings and doors near the avatar, listed again as it walks on.
#[derive(Clone)]
pub struct NearBuildings {
  /// The land they stand on, or `None` on bare ground.
  land: Option<Arc<Land>>,
  /// Where the avatar was when they were listed, in meters east and south.
  listed_at: Option<(f64, f64)>,
  /// The buildings.
  buildings: Vec<NearBuilding>,
  /// The doors.
  doors: Vec<NearDoor>,
}

impl std::fmt::Debug for NearBuildings {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("NearBuildings")
      .field("listed_at", &self.listed_at)
      .field("buildings", &self.buildings.len())
      .field("doors", &self.doors)
      .finish_non_exhaustive()
  }
}

/// The box a shut door leaf fills, where its building stands.
fn shut_leaf(mover: &Mover) -> Option<NearDoor> {
  let bounds = mover.chain.levels[0].solid.bounds()?;
  let half = |axis: usize| (bounds.max[axis] - bounds.min[axis]) / 2.0;
  let middle = |axis: usize| f64::midpoint(bounds.max[axis], bounds.min[axis]);
  let leaf = Collider {
    base: bounds.min[1],
    ..Collider::rect(middle(0), middle(2), half(0), half(2), half(1) * 2.0)
  };

  Some(NearDoor {
    key: mover.key,
    leaf: leaf.placed(
      mover.turn,
      Vec3::new(mover.place[0], mover.place[1], mover.place[2]),
    ),
  })
}

impl NearBuildings {
  /// Nothing listed yet, on `land`.
  #[must_use]
  pub fn new(land: Option<Arc<Land>>) -> Self {
    Self {
      land,
      listed_at: None,
      buildings: Vec::new(),
      doors: Vec::new(),
    }
  }

  /// Lists the buildings and doors round the avatar again if it has walked on since
  /// they were last listed. `east` and `south` are where it is, in meters, on whichever
  /// copy of the map; what is listed is placed on that copy.
  ///
  /// # Errors
  ///
  /// [`GameError::Render`] if a landmark near could not be laid out.
  pub fn keep_up(&mut self, east: f64, south: f64) -> Result<(), GameError> {
    let Some(land) = &self.land else {
      return Ok(());
    };
    let fresh = self.listed_at.is_some_and(|(listed_east, listed_south)| {
      (listed_east - east).hypot(listed_south - south) <= LISTED_AGAIN_AFTER
    });

    if fresh {
      return Ok(());
    }

    let reach = LISTED_WITHIN + LISTED_AGAIN_AFTER;
    let tile = land.world().manifest.tile_size_meters;

    self.buildings.clear();

    // Only what the chunk builder's threads have built: the rest is listed once a step
    // finds it built.
    let sites = land.sites_near_by(east, south, reach, Making::OnlyBuilt)?;
    let doors = land.movers_near_by(east / tile, south / tile, reach, Making::OnlyBuilt)?;

    for near in sites.items {
      for stood in &near.site.standings {
        if let Subject::Building { plan, .. } = &stood.subject {
          let place = [stood.x + near.shift.0, stood.y, stood.z + near.shift.1];

          if (place[0] - east).hypot(place[2] - south) <= reach {
            self.buildings.push(NearBuilding {
              plan: Arc::clone(plan),
              place,
              turn: stood.turn,
            });
          }
        }
      }
    }

    self.doors = doors
      .items
      .iter()
      .filter(|mover| matches!(mover.motion, Motion::Door { .. }))
      .filter_map(shut_leaf)
      .collect();
    self.listed_at = (sites.whole && doors.whole).then_some((east, south));

    Ok(())
  }

  /// The buildings listed.
  #[must_use]
  pub fn buildings(&self) -> &[NearBuilding] {
    &self.buildings
  }

  /// The doors listed.
  #[must_use]
  pub fn doors(&self) -> &[NearDoor] {
    &self.doors
  }
}
