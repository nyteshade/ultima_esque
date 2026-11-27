//! Measuring a walled settlement's gateway from its collision outlines.

use models::{BuildingKind, Collider, Site, SiteThing, WALKER_KNEE, WALKER_RADIUS};

use super::row::{Unmeasured, written};

/// Spacing of the points a gateway is measured at, in metres: a centimetre, the table's
/// own precision.
const SCAN: f64 = 0.01;

/// Spacing of the lines across a gateway it is measured along, in metres.
const SCAN_LINES: f64 = 0.05;

/// How far outside the outermost stone of a gateway, and inside its innermost, the
/// measuring goes on, in metres: a step, so the way in and the way out are measured too.
const SCAN_BEYOND: f64 = 0.5;

/// A collider whose underside is at least this far above the ground does not stop a
/// walker, in metres: an arch over a gate. Same value as in `tests/library/sites.rs`.
const OVERHEAD: f64 = 1.0;

/// True where something at ground level stops a point: something under [`OVERHEAD`]
/// whose top is more than [`WALKER_KNEE`] above the ground, the game's rule
/// (`native/game/src/land/solid_outline.rs`). A gatehouse's floor, which a walker steps
/// up onto, stands in the gap without stopping anyone.
fn stopped(colliders: &[Collider], x: f64, z: f64) -> bool {
  colliders.iter().any(|collider| {
    collider.base < OVERHEAD
      && collider.base + collider.height > WALKER_KNEE
      && collider.blocks(x, z, 0.0)
  })
}

/// The clear stretch of the line across the gateway at `z` that holds `x`: its two ends,
/// no further out than `reach` either way. `None` if `x` itself is stopped.
fn clear_about(colliders: &[Collider], x: f64, z: f64, reach: f64) -> Option<(f64, f64)> {
  if stopped(colliders, x, z) {
    return None;
  }

  let (mut low, mut high) = (x, x);

  while low - SCAN > x - reach && !stopped(colliders, low - SCAN, z) {
    low -= SCAN;
  }

  while high + SCAN < x + reach && !stopped(colliders, high + SCAN, z) {
    high += SCAN;
  }

  Some((low, high))
}

/// Measures a walled settlement's gateway from its collision outlines: where the middle
/// of the way through is along the south wall, and its least clear width from a step
/// outside the outermost stone beside it to a step inside the innermost.
///
/// # Errors
///
/// [`Unmeasured`] if the wall's gap is stopped up, or a walker cannot go straight
/// through it.
pub(crate) fn gateway(
  name: &str,
  site: &Site,
  colliders: &[Collider],
) -> Result<Option<(f64, f64)>, Unmeasured> {
  let Some(wall) = site.parts.iter().find_map(|part| match &part.thing {
    SiteThing::Wall(wall) => Some(*wall),
    _ => None,
  }) else {
    return Ok(None);
  };
  let face = wall.half_depth;
  // A gatehouse stands in the gap: the way through is as long as it is.
  let (mut outer, mut inner) = (face, face - wall.thickness);

  for (plan, part) in site.buildings() {
    if plan.kind == BuildingKind::Gatehouse {
      let (_, half_z) = plan.footprint.half_extent();

      outer = outer.max(part.z + half_z);
      inner = inner.min(part.z - half_z);
    }
  }

  // The widest clear stretch of the wall's own line inside its gap is the gateway.
  let line = face - wall.thickness / 2.0;
  let mut widest: Option<(f64, f64)> = None;
  let mut x = wall.gap.0;

  while x <= wall.gap.1 {
    if let Some((low, high)) = clear_about(colliders, x, line, wall.gap.1 - wall.gap.0) {
      if widest.is_none_or(|(from, to)| high - low > to - from) {
        widest = Some((low, high));
      }

      x = high + SCAN;
    }

    x += SCAN;
  }

  let Some((low, high)) = widest else {
    return Err(Unmeasured(format!(
      "{name}: the gap in its wall is stopped up from end to end"
    )));
  };
  let middle = f64::midpoint(low, high);
  let mut width = high - low;
  let mut z = outer + SCAN_BEYOND;

  while z >= inner - SCAN_BEYOND {
    let Some((from, to)) = clear_about(colliders, middle, z, width) else {
      return Err(Unmeasured(format!(
        "{name}: the way through its gate is stopped at z = {}",
        written(z)
      )));
    };

    // The way through is as wide as its narrowest place either side of the middle.
    width = width.min(2.0 * (middle - from).min(to - middle));
    z -= SCAN_LINES;
  }

  if width < 2.0 * WALKER_RADIUS {
    return Err(Unmeasured(format!(
      "{name}: its gateway is {} m wide, too narrow for a walker of {} m",
      written(width),
      written(2.0 * WALKER_RADIUS)
    )));
  }

  Ok(Some((middle, width)))
}
