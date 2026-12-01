//! The readout's line that says where the nearest way down into a dungeon is.

use world::World;

/// The compass points a way down is said to lie toward, clockwise from north.
const POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

/// Degrees in a full turn, and between two of [`POINTS`].
const FULL_TURN_DEGREES: f64 = 360.0;
/// See [`FULL_TURN_DEGREES`].
const POINT_DEGREES: f64 = 45.0;

/// A landmark a dungeon lies under: a cave or a ruin.
#[derive(Debug, Clone, PartialEq)]
struct Mouth {
  /// Its name.
  name: String,
  /// Its middle, in tiles east and south.
  at: (f64, f64),
}

/// Every way down into a dungeon in a world, to say which is nearest. The browser version
/// names only the nearest landmark of any kind, which is seldom a cave or a ruin; a player
/// had no way to find one to go down.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct WaysDown {
  /// Every landmark a dungeon lies under.
  mouths: Vec<Mouth>,
  /// The map's size in tiles, east and south, round which it repeats.
  span: (f64, f64),
}

impl WaysDown {
  /// The ways down in `world`.
  pub(super) fn of(world: &World) -> Self {
    let manifest = &world.manifest;

    Self {
      mouths: manifest
        .landmarks
        .iter()
        .filter(|landmark| rules::interiors::DungeonStyle::under(&landmark.model).is_some())
        .map(|landmark| Mouth {
          name: landmark.name.clone(),
          at: (landmark.x, landmark.y),
        })
        .collect(),
      span: (
        f64::from(manifest.width_tiles),
        f64::from(manifest.height_tiles),
      ),
    }
  }

  /// The line for someone at `x`, `y` (in tiles): the nearest way down, how many tiles off
  /// and toward which point of the compass, or that E goes down where `at_mouth` says they
  /// stand at one. `None` in a world with none.
  pub(super) fn line(&self, x: f64, y: f64, at_mouth: bool) -> Option<String> {
    let across = |from: f64, to: f64, span: f64| {
      let gap = (to - from).rem_euclid(span);

      if gap > span / 2.0 { gap - span } else { gap }
    };
    let (mouth, east, south) = self
      .mouths
      .iter()
      .map(|mouth| {
        (
          mouth,
          across(x, mouth.at.0, self.span.0),
          across(y, mouth.at.1, self.span.1),
        )
      })
      .min_by(|a, b| a.1.hypot(a.2).total_cmp(&b.1.hypot(b.2)))?;

    if at_mouth {
      return Some(format!("way down {}: E goes down", mouth.name));
    }

    // The bearing clockwise from north, and the point of the compass nearest it.
    let bearing = east
      .atan2(-south)
      .to_degrees()
      .rem_euclid(FULL_TURN_DEGREES);
    let off = |point: u32| {
      let gap = (bearing - f64::from(point) * POINT_DEGREES).rem_euclid(FULL_TURN_DEGREES);

      gap.min(FULL_TURN_DEGREES - gap)
    };
    let point = POINTS
      .iter()
      .zip(0_u32..)
      .min_by(|a, b| off(a.1).total_cmp(&off(b.1)))
      .map_or(POINTS[0], |(point, _)| *point);

    let tiles = format!("{:.0}", east.hypot(south));
    let unit = if tiles == "1" { "tile" } else { "tiles" };

    Some(format!("way down {}, {tiles} {unit} {point}", mouth.name))
  }
}
