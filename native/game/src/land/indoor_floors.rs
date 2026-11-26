//! The ground the land has built, as a walker stands on it: floors, plinths and steps.

use std::f64::consts::FRAC_1_SQRT_2;

use models::{
  BuildingPlan, Collider, DOOR_APPROACH, FOOTING_DEPTH, Footprint, STEP_GOING, STEP_RISE, Vec3,
};
use render::{ChunkCoord, RenderError};

use super::built::{DoorSteps, Plinth};
use super::land::Land;
use super::solid_ground::BuiltGround;
use super::standing::Standing;
use super::subject::Subject;

/// A box from `bottom` up to `top`, in metres above its model's ground, over a rectangle
/// in the model's own space.
fn slab(x: f64, z: f64, half_width: f64, half_depth: f64, bottom: f64, top: f64) -> Collider {
  Collider {
    base: bottom,
    ..Collider::rect(x, z, half_width, half_depth, top - bottom)
  }
}

/// The ground floor of a building, in the building's own space: its whole outline over
/// its walls, from the bottom of its footing up to the floor (`BuildingPlan::floor_level`
/// of the ground storey, one step above the ground outside). The doorways' thresholds
/// are part of it. The storeys above are not here: their floors and the treads up to
/// them are not in the plan's outlines yet.
fn ground_floor(plan: &BuildingPlan) -> Collider {
  let top = plan.floor_level(0);

  match plan.footprint {
    Footprint::Rect { width, depth } => {
      slab(0.0, 0.0, width / 2.0, depth / 2.0, -FOOTING_DEPTH, top)
    }
    Footprint::Round { radius, .. } => Collider {
      base: -FOOTING_DEPTH,
      ..Collider::round(0.0, 0.0, radius, top + FOOTING_DEPTH)
    },
  }
}

/// A plinth as it is built (`Plinth::model`): a block whose top is its building's own
/// ground, going `depth` down.
fn plinth_block(plinth: &Plinth) -> Collider {
  if plinth.round {
    Collider {
      base: -plinth.depth,
      ..Collider::round(0.0, 0.0, plinth.half_width, plinth.depth)
    }
  } else {
    slab(
      0.0,
      0.0,
      plinth.half_width,
      plinth.half_depth,
      -plinth.depth,
      0.0,
    )
  }
}

/// A flight of steps as it is built (`DoorSteps::model`): the landing before the door,
/// level with the building's own ground, and each tread below it, a rise lower and a
/// going further out. Each goes down as far as a building's own footing below the
/// flight's foot, which is below the ground there.
fn treads(steps: &DoorSteps) -> Vec<Collider> {
  let half = steps.width / 2.0;
  let bottom = -steps.drop() - FOOTING_DEPTH;
  let landing = slab(
    0.0,
    DOOR_APPROACH / 2.0,
    half,
    DOOR_APPROACH / 2.0,
    bottom,
    0.0,
  );

  std::iter::once(landing)
    .chain((1..=steps.steps).map(|step| {
      let from = DOOR_APPROACH + f64::from(step - 1) * STEP_GOING;

      slab(
        0.0,
        from + STEP_GOING / 2.0,
        half,
        STEP_GOING / 2.0,
        bottom,
        -f64::from(step) * STEP_RISE,
      )
    }))
    .collect()
}

/// The ground one standing thing has built, in the thing's own space: nothing for a
/// thing that is only walked round.
fn built_by(stood: &Standing) -> Vec<Collider> {
  match &stood.subject {
    Subject::Building { plan, .. } => vec![ground_floor(plan)],
    Subject::Plinth(plinth) => vec![plinth_block(plinth)],
    Subject::Steps(steps) => treads(steps),
    Subject::Yard(_)
    | Subject::Prop(_)
    | Subject::Monument(_)
    | Subject::Wall(_)
    | Subject::Bridge(_) => Vec::new(),
  }
}

/// The floors, plinths and steps of the land's settlements.
///
/// These are the outlines of meshes the land draws (`BuildingPlan`'s floor,
/// `Plinth::model`, `DoorSteps::model`), which carry none of their own: once those
/// models list them in their `colliders`, a walker stands on them through the things of
/// the chunk like everything else and this has nothing left to add.
impl BuiltGround for Land {
  fn built(&self, chunk: ChunkCoord) -> Result<Vec<Collider>, RenderError> {
    let manifest = &self.world().manifest;
    let span = f64::from(manifest.chunk_tiles) * manifest.tile_size_meters;
    let corner = (f64::from(chunk.cx) * span, f64::from(chunk.cy) * span);
    let mut built = Vec::new();

    // As `Land::chunk` shares a settlement out: each thing belongs to the one chunk its
    // own origin is in, by the copy of the settlement nearest the chunk.
    for near in self.sites_near(
      corner.0 + span / 2.0,
      corner.1 + span / 2.0,
      span * FRAC_1_SQRT_2,
    )? {
      for stood in &near.site.standings {
        let (x, z) = (
          stood.x + near.shift.0 - corner.0,
          stood.z + near.shift.1 - corner.1,
        );

        if (0.0..span).contains(&x) && (0.0..span).contains(&z) {
          built.extend(
            built_by(stood)
              .iter()
              .map(|piece| piece.placed(stood.turn, Vec3::new(x, stood.y, z))),
          );
        }
      }
    }

    Ok(built)
  }
}
