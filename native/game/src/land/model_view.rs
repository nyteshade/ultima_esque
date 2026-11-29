//! One model looked at alone: `--model NAME`.

use models::{LodChain, named_model};
use render::{Camera, LooseThing, ModelId, PlacedThing};
use world::js_number::max;
use world::{World, WorldSampler};

use super::model_book::ModelBook;
use crate::game_error::GameError;
use crate::options::Options;

/// How far the camera stands from the model's middle, as a multiple of the radius of the
/// ball that holds it. The view spans 60 degrees top to bottom, so the ball fills the
/// picture's height from 2 radii off (1 / sin 30°); a fifth more leaves a margin.
const RADII_AWAY: f64 = 2.4;

/// How far above level the camera looks down on the model from, in degrees: enough to
/// show a roof's slope and a crown's top without hiding what stands under them.
const LOOK_DOWN_DEGREES: f64 = 14.0;

/// The smallest ball the camera is set back for, in meters: a toadstool is still looked at
/// from far enough that the camera's nearest drawn distance does not cut into it.
const SMALLEST_RADIUS: f64 = 0.6;

/// One model stood alone for its picture.
#[derive(Debug, Clone)]
pub struct ModelView {
  /// The number the scene is to know the model by.
  pub id: ModelId,
  /// The model at all four levels.
  pub chain: LodChain,
  /// Where it stands and how it is turned.
  pub thing: LooseThing,
  /// Where the picture is taken from.
  pub camera: Camera,
}

/// The model `--model` names, stood on the ground at `--at` (or the world's first
/// landmark) and turned by `--turn`, with a camera south of it that holds all of it,
/// looking a little down. `None` when no model was asked for.
///
/// # Errors
///
/// [`GameError::Argument`] when the catalog has no model of that name, listing the names
/// it has, and [`GameError::World`] when the world's grids are not square.
pub fn model_view(options: &Options, world: &World) -> Result<Option<ModelView>, GameError> {
  let Some(name) = options.land.model.as_deref() else {
    return Ok(None);
  };
  let quality = options.land.quality_in(&options.mode);
  let mut rungs = Vec::new();

  for rung in 0..LodChain::RUNGS {
    rungs.push(
      named_model(name, LodChain::rung_detail(rung, quality)).ok_or_else(|| {
        GameError::Argument(format!(
          "--model {name}, expected one of: {}",
          models::model_names().join(", ")
        ))
      })?,
    );
  }

  // The even rungs are the four levels, the odd ones lie between.
  let between = rungs.iter().skip(1).step_by(2).cloned().collect();
  let Ok(levels) = <[models::Model; 4]>::try_from(rungs.into_iter().step_by(2).collect::<Vec<_>>())
  else {
    return Ok(None);
  };
  let chain = LodChain { levels, between };
  let manifest = &world.manifest;
  let sampler = WorldSampler::new(world)?;
  let tile = manifest.tile_size_meters;
  let (x, y) = options
    .at
    .or_else(|| {
      manifest
        .landmarks
        .first()
        .map(|landmark| (landmark.x, landmark.y))
    })
    .unwrap_or((0.0, 0.0));
  let ground = max(manifest.sea_level, sampler.height_at(x, y)) * tile;
  let bounds = chain.levels[0].bounds();
  let (radius, middle) = bounds.map_or((SMALLEST_RADIUS, 0.0), |bounds| {
    let [width, height, depth] = bounds.size();

    (
      ((width * width + height * height + depth * depth).sqrt() / 2.0).max(SMALLEST_RADIUS),
      (bounds.min[1] + bounds.max[1]) / 2.0,
    )
  });
  let place = [x * tile, ground, y * tile];
  let target = [place[0], ground + middle, place[2]];
  let away = radius * RADII_AWAY;
  let tilt = LOOK_DOWN_DEGREES.to_radians();
  // From the south, where a model's front faces.
  let camera = Camera::looking_at(
    [
      target[0],
      target[1] + away * tilt.sin(),
      target[2] + away * tilt.cos(),
    ],
    target,
  );

  Ok(Some(ModelView {
    id: ModelId(ModelBook::prop_count()),
    chain,
    thing: LooseThing {
      model: ModelId(ModelBook::prop_count()),
      place,
      // Clockwise seen from above is a negative turn about the vertical.
      turn: PlacedThing::turned_about_vertical(-options.land.turn_degrees.to_radians()),
      scale: 1.0,
      tint: [1.0; 3],
      leaf_tint: [1.0; 3],
      level: options.land.level,
    },
    camera,
  }))
}
