//! A route file of either kind.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::route::Route;
use super::walk_route::WalkRoute;
use crate::game_error::GameError;

/// The entry of a route file that says what kind of route it is.
const KIND_KEY: &str = "kind";

/// The kind a walk's file names. A file that names no kind is a flight, as every route
/// was before there was an avatar to walk one.
const WALK_KIND: &str = "walk";

/// The kind a flight's file may name.
const FLIGHT_KIND: &str = "flight";

/// A route a bench follows: flown by the free camera, or walked by the avatar.
#[derive(Debug, Clone, PartialEq)]
pub enum BenchRoute {
  /// A flight of the free camera, with no avatar.
  Flight(Route),
  /// A walk of the avatar, with the camera behind it.
  Walk(WalkRoute),
}

impl BenchRoute {
  /// Reads a route of either kind from JSON text. A file with `"kind": "walk"` is a walk;
  /// one with `"kind": "flight"` or no `kind` is a flight.
  ///
  /// # Errors
  ///
  /// A message saying what is wrong: not JSON, a kind that is neither, or what
  /// [`Route::parse`] or [`WalkRoute::checked`] refuses.
  pub fn parse(text: &str) -> Result<Self, String> {
    let mut document: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let kind = document
      .as_object_mut()
      .and_then(|entries| entries.remove(KIND_KEY));

    match kind.as_ref().and_then(Value::as_str) {
      Some(WALK_KIND) => serde_json::from_value::<WalkRoute>(document)
        .map_err(|error| error.to_string())?
        .checked()
        .map(Self::Walk),
      Some(FLIGHT_KIND) => Route::parse(&document.to_string()).map(Self::Flight),
      None if kind.is_none() => Route::parse(text).map(Self::Flight),
      _ => Err(format!(
        "kind is {}, expected \"{WALK_KIND}\" or \"{FLIGHT_KIND}\"",
        kind.unwrap_or(Value::Null)
      )),
    }
  }

  /// Reads a route file of either kind.
  ///
  /// # Errors
  ///
  /// [`GameError::ReadRoute`] if the file cannot be read, or [`GameError::Route`] with the
  /// message of [`BenchRoute::parse`].
  pub fn load(path: &Path) -> Result<Self, GameError> {
    let text = fs::read_to_string(path).map_err(|source| GameError::ReadRoute {
      path: path.to_path_buf(),
      source,
    })?;

    Self::parse(&text).map_err(|message| GameError::Route {
      path: path.to_path_buf(),
      message,
    })
  }
}
