//! The gates that stand at the waystones by night and carry a traveller between them:
//! which stones are joined in rings, when a gate is open, where it leads on each night of
//! the moon's month, what light it gives and what the HUD says of it. Mirrors
//! `renderer/waystone-gates.js`, one rule to a file, and `renderer/gate-light.js`
//! (`gate_lights`: everything there is to draw of the gates in a frame). Stepping through is `gate_crossing`.

mod gate_destination;
mod gate_glow;
mod gate_lights;
mod gate_notice;
mod gate_openness;
mod gate_rings;
mod gate_state;
mod lunar_night;
mod nearest_gate;

pub use gate_destination::gate_destination;
pub use gate_glow::{GLOW_FULL_MOON, GLOW_NEW_MOON, gate_glow};
pub use gate_lights::{
  GATE_HEIGHT, GATE_LIFT, GATE_SEEN_FROM, GATE_WIDTH, GateLamp, GateLight, GateLights, LAMP_DECAY,
  LAMP_FULL, LAMP_REACH, WAVER, WAVER_RATE, gate_lights,
};
pub use gate_notice::{GATE_NOTICED_WITHIN, MOONRISE_HOUR, MOONSET_HOUR, gate_notice};
pub use gate_openness::{MOON_UP_FROM, MOON_UP_FULL, SUN_DOWN_FROM, SUN_DOWN_FULL, gate_openness};
pub use gate_rings::{GATE_MODEL, GATE_MONTH, GateRings, GateStone, gate_rings};
pub use gate_state::{GateSky, GateState, gate_state};
pub use lunar_night::lunar_night;
pub use nearest_gate::{NearestGate, nearest_gate};
