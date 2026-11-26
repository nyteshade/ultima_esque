//! How a building meets the ground it stands on: the one rule every building is set by.

use models::{
  BuildingPlan, Collider, ColliderShape, DOOR_APPROACH, FLOOR_RISE, FOOTING_DEPTH, Footprint,
  STEP_RISE, Vec3,
};

use super::built::{DoorSteps, Plinth};
use super::ground::{Ground, GroundSpan};

/// How far above mean sea level the lowest ground under a building must be, in metres:
/// above high water (the tide rises 0.14 m, `rules::tide_height`) and the swell that
/// rides on it, with a hand's breadth to spare.
pub const DRY_ABOVE_SEA: f64 = 0.4;

/// The most the ground may fall across a building's outline, in metres. Past this the
/// base that makes up the difference would be taller than a low storey (2.6 m): that is
/// an undercroft, which wants building as rooms, not filling with rubble.
pub const MOST_FALL: f64 = 2.5;

/// How much of the footing every building has (`models::FOOTING_DEPTH`) is left in the
/// ground at the lowest corner before a plinth is built under it, in metres: a hand's
/// breadth, so no daylight shows under a wall whose ground was measured a little off.
const FOOTING_COVER: f64 = 0.1;

/// How far a plinth stands out beyond the walls it carries, in metres: a course of
/// dressed stone, as the offset at the foot of a real wall.
pub const PLINTH_PROUD: f64 = 0.25;

/// How far a plinth goes below the lowest ground under it, in metres.
const PLINTH_BELOW: f64 = 0.3;

/// Plinths are built in depths of whole multiples of this, in metres, and in sizes of
/// whole multiples of [`PLINTH_SIZE_STEP`], so that buildings on like slopes share one
/// plinth model.
const PLINTH_DEPTH_STEP: f64 = 0.5;

/// See [`PLINTH_DEPTH_STEP`].
const PLINTH_SIZE_STEP: f64 = 0.25;

/// The most steps a flight outside a door has: a storey's worth (15 × 0.17 m = 2.55 m,
/// just over [`MOST_FALL`]). A door higher above its ground than that has no way up to
/// it, and the building is not built there.
const MOST_STEPS: u32 = 15;

/// How much wider than its doorway a flight of steps is, in metres: a foot each side.
const STEPS_WIDER: f64 = 0.6;

/// Colour of the stone plinths and steps are built of, as three sRGB bytes: the grey of
/// a village's wall, `#8e8a7c` in `renderer/interiors/rooms/village-green.js`.
pub const FOOTING_STONE: [u8; 3] = [0x8e, 0x8a, 0x7c];

/// A flight of steps and where it is, in its building's own space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
  /// The flight.
  pub steps: DoorSteps,
  /// Where the foot of the wall under the doorway is: metres east of the building's
  /// middle.
  pub x: f64,
  /// Metres south of the building's middle.
  pub z: f64,
  /// The way the door faces, as a turn about the vertical, in radians.
  pub turn: f64,
}

/// How one building meets its ground.
#[derive(Debug, Clone, PartialEq)]
pub struct Footing {
  /// Height the building's own ground (its y = 0) is set at, in metres above the sea:
  /// the highest ground under it, so that no ground comes up through its floor.
  pub base: f64,
  /// The ground under its outline.
  pub span: GroundSpan,
  /// The base built under it, where the ground falls away by more than its own footing
  /// hides.
  pub plinth: Option<Plinth>,
  /// The steps at each door that is more than a step above the ground before it.
  pub flights: Vec<Flight>,
}

/// Why a building cannot stand somewhere.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Unfit {
  /// The ground under it is within [`DRY_ABOVE_SEA`] of the sea, or under it.
  Wet,
  /// The ground falls more than [`MOST_FALL`] across it: by this much, in metres.
  Steep(f64),
  /// A door opens into rising ground, or stands more than [`MOST_STEPS`] steps above
  /// the ground before it.
  Door,
}

/// The ground a building covers where it stands: its outline over its walls, at a place
/// and a turn.
#[must_use]
pub(super) fn outline_of(plan: &BuildingPlan, x: f64, z: f64, turn: f64) -> Collider {
  let outline = match plan.footprint {
    Footprint::Rect { width, depth } => {
      Collider::rect(0.0, 0.0, width / 2.0, depth / 2.0, plan.eaves())
    }
    Footprint::Round { radius, .. } => Collider::round(0.0, 0.0, radius, plan.eaves()),
  };

  outline.placed(turn, Vec3::new(x, 0.0, z))
}

/// An outline grown by `by` metres all round.
#[must_use]
pub(super) fn grown(outline: &Collider, by: f64) -> Collider {
  Collider {
    shape: match outline.shape {
      ColliderShape::Rect {
        half_width,
        half_depth,
      } => ColliderShape::Rect {
        half_width: half_width + by,
        half_depth: half_depth + by,
      },
      ColliderShape::Round { radius } => ColliderShape::Round {
        radius: radius + by,
      },
    },
    ..*outline
  }
}

/// A measure rounded up to a whole multiple of `step`.
fn stepped_up(measure: f64, step: f64) -> f64 {
  (measure / step).ceil() * step
}

/// The flight a doorway needs, if any: the fewest steps whose foot is no more than one
/// step above the ground it lands on. `face` is the foot of the wall under the doorway
/// and `out` the way the door faces, both in the map's own space.
fn flight_for(
  ground: &Ground<'_>,
  base: f64,
  face: Vec3,
  out: Vec3,
  width: f64,
) -> Result<Option<DoorSteps>, Unfit> {
  let before = face + out * DOOR_APPROACH;

  // Ground that stands above the floor where someone waits to go in buries the door.
  if ground.height(before.x, before.z) > base + FLOOR_RISE {
    return Err(Unfit::Door);
  }

  for steps in 0..=MOST_STEPS {
    let flight = DoorSteps {
      width,
      steps,
      stone: FOOTING_STONE,
    };
    let foot = face + out * flight.reach();

    if base - flight.drop() <= ground.height(foot.x, foot.z) + STEP_RISE {
      return Ok((steps > 0).then_some(flight));
    }
  }

  Err(Unfit::Door)
}

/// Works out how a building of `plan` meets the ground at a place (metres east and
/// south on the map) and a turn, or why it cannot stand there.
///
/// The rule: the building's own ground is set at the highest ground under its outline,
/// so nothing comes up through its floor; where the lowest ground is further below that
/// than the building's own footing reaches, a plinth is built under it down to below
/// the lowest ground; and each outside door gets as many steps as bring its threshold
/// down to the ground before it.
///
/// # Errors
///
/// [`Unfit`] where the ground is too wet, falls too far, or leaves a door with no way
/// up to it.
pub(super) fn footing(
  ground: &Ground<'_>,
  plan: &BuildingPlan,
  x: f64,
  z: f64,
  turn: f64,
) -> Result<Footing, Unfit> {
  let outline = grown(&outline_of(plan, x, z, turn), PLINTH_PROUD);
  let span = ground.span(&outline);

  if span.low < ground.sea() + DRY_ABOVE_SEA {
    return Err(Unfit::Wet);
  }

  if span.fall() > MOST_FALL {
    return Err(Unfit::Steep(span.fall()));
  }

  let base = span.high;
  let (half_width, half_depth) = plan.footprint.half_extent();
  let plinth = (span.fall() > FOOTING_DEPTH - FOOTING_COVER).then(|| Plinth {
    half_width: stepped_up(half_width + PLINTH_PROUD, PLINTH_SIZE_STEP),
    half_depth: stepped_up(half_depth + PLINTH_PROUD, PLINTH_SIZE_STEP),
    depth: stepped_up(span.fall() + PLINTH_BELOW, PLINTH_DEPTH_STEP),
    round: plan.footprint.is_round(),
    stone: FOOTING_STONE,
  });
  let mut flights = Vec::new();

  for opening in plan.entrances() {
    let Some(frame) = plan.opening_frame(opening) else {
      continue;
    };
    // The frame's origin is on the wall's middle plane, or for a round tower on its
    // inside face: the outside face is half the wall, or all of it, further out.
    let to_face = if plan.footprint.is_round() {
      plan.wall_depth(opening)
    } else {
      plan.wall_depth(opening) / 2.0
    };
    let local = frame.origin + frame.z * to_face;
    let face = Vec3::new(local.x, 0.0, local.z).turned_y(turn) + Vec3::new(x, 0.0, z);
    let out = Vec3::new(frame.z.x, 0.0, frame.z.z).turned_y(turn);

    if let Some(steps) = flight_for(ground, base, face, out, opening.width + STEPS_WIDER)? {
      flights.push(Flight {
        steps,
        x: local.x,
        z: local.z,
        turn: frame.z.x.atan2(frame.z.z),
      });
    }
  }

  Ok(Footing {
    base,
    span,
    plinth,
    flights,
  })
}
