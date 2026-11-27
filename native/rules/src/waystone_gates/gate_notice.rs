//! What the HUD says of the gate at the nearest waystone. Mirrors `gateNotice` in
//! `renderer/waystone-gates.js`.

use world::js_number::number_text;

use super::gate_destination::gate_destination;
use super::gate_openness::gate_openness;
use super::gate_rings::GateRings;
use super::gate_state::GateSky;
use super::lunar_night::lunar_night;
use super::nearest_gate::NearestGate;

/// How near a waystone the HUD speaks of its gate, in meters: three tiles, about as far as
/// its oval stands out from the ground round it in the middle zoom's view of eleven tiles.
/// Same value as `GATE_NOTICED_WITHIN` in waystone-gates.js.
pub const GATE_NOTICED_WITHIN: f64 = 30.0;

/// The hour at which the moon rises, 0–24. The daylight rule puts the moon opposite the
/// sun, which sets at 18. Same value as `MOONRISE_HOUR` in waystone-gates.js.
pub const MOONRISE_HOUR: f64 = 18.0;

/// The hour at which the moon sets. Same value as `MOONSET_HOUR` in waystone-gates.js.
pub const MOONSET_HOUR: f64 = 6.0;

/// Hours in a day. Same value as `DAY_HOURS` in waystone-gates.js.
const DAY_HOURS: f64 = 24.0;

/// Says what the HUD says of the gate at the nearest waystone. `near` is what
/// `nearest_gate` found and `hour` the hour of the day, 0–24. Nothing when no waystone is
/// near. Near an open gate, where it leads tonight; near a shut one, when it next opens;
/// near a stone with no gate, that.
pub fn gate_notice(
  rings: &GateRings,
  near: Option<NearestGate>,
  sky: &GateSky,
  hour: f64,
) -> String {
  let Some(near) = near.filter(|near| near.meters < GATE_NOTICED_WITHIN) else {
    return String::new();
  };
  let Some(stone) = rings.stones.get(near.stone) else {
    return String::new();
  };

  if stone.ring.is_none() {
    return "No gate stands at this waystone".to_owned();
  }

  let night = lunar_night(sky.moon_phase, rings.ring_size);
  let destination = gate_destination(rings, near.stone, night);

  if gate_openness(sky.sun_height, sky.moon_height) > 0.0 {
    return destination.and_then(|to| rings.stones.get(to)).map_or_else(
      || "Every gate leads here tonight; this one is at rest".to_owned(),
      |to| format!("The gate leads to {} tonight", to.name),
    );
  }

  let wait = (((MOONRISE_HOUR - hour) % DAY_HOURS) + DAY_HOURS) % DAY_HOURS;
  let hours = wait.ceil();

  if hours <= 1.0 {
    "The gate opens at moonrise, within the hour".to_owned()
  } else {
    format!(
      "The gate opens at moonrise, in {} hours",
      number_text(hours)
    )
  }
}
