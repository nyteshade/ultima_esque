//! `--landmark NAME`: standing before one of the world's landmarks, looking at it.

use std::sync::Arc;

use models::{BuildingKind, Monument, Vec3};
use world::World;

use super::land::Land;
use super::subject::Subject;
use crate::game_error::GameError;
use crate::options::Options;

/// How far from a landmark's middle the view stands, in metres, by its model: outside a
/// town's gate (its wall is 48 m from its middle), a village's, a keep's (29 m) and a
/// citadel's (55 m), each with room to see the gatehouse whole; and a few paces from
/// anything smaller, whose largest is 12 m across.
const STAND_OFF: [(&str, f64); 4] = [
  ("town", 70.0),
  ("village", 50.0),
  ("keep", 50.0),
  ("citadel", 80.0),
];

/// See [`STAND_OFF`]: for every other landmark.
const STAND_OFF_SMALL: f64 = 14.0;

/// The name that lists the landmarks in place of naming one.
const LIST: &str = "list";

/// The options with `--landmark NAME` worked out: `--at` set to a place before the
/// landmark's front (unless `--at` was given) and `--yaw` to the bearing from there to
/// the landmark (unless `--yaw` was given). Options that name no landmark come back as
/// they are. A name is matched whole, without regard to case; failing that, a name that
/// only one landmark starts with.
///
/// # Errors
///
/// [`GameError::Argument`] when no landmark, or more than one, answers to the name,
/// listing the names there are, and [`GameError::Render`] if the landmark could not be
/// laid out.
pub fn at_landmark(options: &Options, world: &Arc<World>) -> Result<Options, GameError> {
  let Some(name) = options
    .land
    .landmark
    .as_deref()
    .filter(|name| *name != LIST)
  else {
    return Ok(options.clone());
  };
  let landmarks = &world.manifest.landmarks;
  let wanted = name.to_lowercase();
  let whole = landmarks
    .iter()
    .find(|landmark| landmark.name.to_lowercase() == wanted);
  let mut starting = landmarks
    .iter()
    .filter(|landmark| landmark.name.to_lowercase().starts_with(&wanted));
  let found = whole.or_else(|| match (starting.next(), starting.next()) {
    (Some(only), None) => Some(only),
    _ => None,
  });
  let Some(landmark) = found else {
    return Err(GameError::Argument(format!(
      "--landmark {name}, expected one of: {}",
      landmarks
        .iter()
        .map(|landmark| landmark.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
    )));
  };
  let tile = world.manifest.tile_size_meters;
  let off = STAND_OFF
    .iter()
    .find(|(model, _)| *model == landmark.model)
    .map_or(STAND_OFF_SMALL, |(_, off)| *off);
  // A landmark's front faces its own south, turned as the landmark is; a monument's
  // faces the way it was stood, which for a cave's mouth is down its slope.
  let stood = if off > STAND_OFF_SMALL {
    None
  } else {
    let index = landmarks
      .iter()
      .position(|other| std::ptr::eq(other, landmark))
      .unwrap_or(0);

    Land::new(Arc::clone(world), options.land.quality_in(&options.mode))
      .site(index)?
      .standings
      .first()
      .map(|stood| stood.turn)
  };
  let before = Vec3::new(0.0, 0.0, off / tile).turned_y(stood.unwrap_or(landmark.rotation));
  let at = options
    .at
    .unwrap_or((landmark.x + before.x, landmark.y + before.z));
  let (east, south) = (landmark.x - at.0, landmark.y - at.1);
  let mut options = options.clone();

  options.at = Some(at);
  // A bearing of 0 is north, toward smaller y.
  options.yaw_degrees = options
    .yaw_degrees
    .or(Some(east.atan2(-south).to_degrees()));

  Ok(options)
}

/// Prints every landmark of the world when `--landmark list` was asked for: its number,
/// name, model and place, and what fitting it to its ground came to. Says whether it
/// did, so the caller draws nothing.
///
/// # Errors
///
/// [`GameError::World`] if the world cannot be read, or [`GameError::Render`] if a
/// landmark could not be laid out.
pub fn list_landmarks(options: &Options) -> Result<bool, GameError> {
  if options.land.landmark.as_deref() != Some(LIST) {
    return Ok(false);
  }

  let world = Arc::new(World::load(&options.world)?);
  let land = Land::new(Arc::clone(&world), options.land.quality_in(&options.mode));

  for (index, landmark) in world.manifest.landmarks.iter().enumerate() {
    let site = land.site(index)?;

    let has =
      |wanted: &dyn Fn(&Subject) -> bool| site.standings.iter().any(|stood| wanted(&stood.subject));
    let extras: Vec<&str> = [
      (
        "mill",
        has(&|subject| {
          matches!(subject, Subject::Building { plan, .. } if plan.kind == BuildingKind::Windmill)
        }),
      ),
      (
        "lighthouse",
        has(&|subject| {
          matches!(subject, Subject::Building { plan, .. } if plan.kind == BuildingKind::Lighthouse)
        }),
      ),
      (
        "pier",
        has(&|subject| matches!(subject, Subject::Monument(Monument::Pier))),
      ),
      (
        "scarecrow",
        has(&|subject| matches!(subject, Subject::Monument(Monument::Scarecrow))),
      ),
    ]
    .into_iter()
    .filter_map(|(name, there)| there.then_some(name))
    .collect();

    println!(
      "{index:3} {:24} {:8} at {:6.1},{:6.1}: {} things [{}]; {}",
      landmark.name,
      landmark.model,
      landmark.x,
      landmark.y,
      site.standings.len(),
      extras.join(" "),
      site.report.line()
    );
  }

  Ok(true)
}
