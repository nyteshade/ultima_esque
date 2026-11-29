//! Lays the town bench's walk in the world's town as it stands (`game::town_walk`) and
//! writes it into `native/bench/routes/through-a-town-on-foot.json`, keeping the route's
//! other settings. The browser's tools cannot see the native town's layout, so this is
//! where the town route comes from (tools/bench/find-routes.mjs leaves it alone).
//!
//! Run from `native/`: `cargo run --release -p game --example lay_town_walk`.

use std::path::Path;
use std::sync::Arc;

use game::{Options, shared_land, town_walk};
use rules::avatar::WALK_SPEED;
use world::World;

/// The world laid in, from this crate's folder.
const WORLD: &str = "../../build/worlds/meridian";

/// The route file written, from this crate's folder.
const ROUTE: &str = "../bench/routes/through-a-town-on-foot.json";

/// Waypoints are written to a hundredth of a tile, 10 cm: finer than the half-meter grid
/// they were found on.
const HUNDREDTHS: f64 = 100.0;

/// The walk is given this many times as long as walking it on the level takes: room for
/// every turn, slope and doorway on the way.
const TIME_SLACK: f64 = 2.0;

/// Where the waypoints go in the text, before they are written on one line.
const WAYPOINTS: &str = "WAYPOINTS";

/// What the route says it is.
const DESCRIPTION: &str = "A walk on foot through the walled town that comes first by name, laid in \
the town as the native game stands it (game::town_walk): from just inside the gate up to the \
town's water, out along the cross street most of the way to the wall, and back to the gate, \
each leg the shortest clear way between the town's houses, stalls and walls, with the camera \
low behind the avatar so doors, eaves and lamps pass close by.";

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let here = Path::new(env!("CARGO_MANIFEST_DIR"));
  let world = Arc::new(World::load(&here.join(WORLD))?);
  // The route is laid at the stock triangle budget, as it always was: a model built more
  // finely has colliders of its own, and a waypoint could move.
  let mut options = Options::from_arguments(std::iter::empty())?;

  options.land.quality = Some(1.0);

  let land = shared_land(&world, &options).ok_or("no land to lay a walk in")?;
  let walk = town_walk(&world, &land)?;
  let path = here.join(ROUTE);
  let mut route: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path)?)?;

  let line = walk
    .iter()
    .map(|[x, y]| {
      format!(
        "[{}, {}]",
        (x * HUNDREDTHS).round() / HUNDREDTHS,
        (y * HUNDREDTHS).round() / HUNDREDTHS
      )
    })
    .collect::<Vec<_>>()
    .join(", ");

  let length: f64 = walk
    .windows(2)
    .map(|pair| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]))
    .sum();

  route["description"] = serde_json::Value::from(DESCRIPTION);
  route["mostSeconds"] = serde_json::Value::from((TIME_SLACK * length / WALK_SPEED).ceil());
  // The waypoints on one line, as find-routes.mjs writes every route's.
  route["waypointsTiles"] = serde_json::Value::from(WAYPOINTS);

  let text = serde_json::to_string_pretty(&route)?
    .replace(&format!("\"{WAYPOINTS}\""), &format!("[{line}]"));

  std::fs::write(&path, text + "\n")?;
  println!("{} waypoints written to {}", walk.len(), path.display());

  Ok(())
}
