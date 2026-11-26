//! Stepping through a waystone's gate: when the traveller is taken, where beside the far
//! stone they are set down, how the view fades across, and that the gate they arrive at
//! does not take them straight back. Mirrors `renderer/gate-crossing.js`, one rule to a
//! file, and `renderer/gate-travel.js` (`GateTravel`: the one thing to call each frame,
//! which joins the gates to the crossing). Which gates are open and where they lead is `waystone_gates`.

mod arrival_ground;
mod arrival_spot;
mod crossing;
mod gate_travel;

pub use arrival_ground::arrival_ground;
pub use arrival_spot::{
  ARRIVE_AWAY, ARRIVE_RINGS, ARRIVE_STEP, ARRIVE_WAYS, Arrival, arrival_spot,
};
pub use crossing::{
  CrossingStage, FADE_IN_SECONDS, FADE_OUT_SECONDS, GATE_RADIUS, GateApproach, GateCrossing,
  GateStep,
};
pub use gate_travel::{GateTravel, GateTravelStep, GateTraveller, GateWorld};
