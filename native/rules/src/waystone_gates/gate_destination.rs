//! Where a stone's gate leads on a night of the month. Mirrors `gateDestination` in
//! `renderer/waystone-gates.js`.

use super::gate_rings::GateRings;

/// Says where a stone's gate leads on a night of the month: the place in `rings.stones`
/// of the stone it leads to. `stone` is a stone's place in `rings.stones` and `night`
/// what `lunar_night` gives.
///
/// On night `p` every gate of a ring leads to that ring's stone `p`. The gate at stone
/// `p` itself, where the traveller already is, leads across to stone `p` of the next
/// ring, so the rings are joined at the night's stones and every stone can be reached
/// from every other within one month.
///
/// `None` for a stone with no gate tonight (-1 in the JavaScript): one left over, one
/// that is not in the list, a night that is none, or the night's stone of a world with
/// only one ring, which has nowhere further to lead.
pub fn gate_destination(rings: &GateRings, stone: usize, night: Option<u32>) -> Option<usize> {
  let from = rings.stones.get(stone)?;
  let (ring, place) = (from.ring?, from.place?);
  let night = night.filter(|&night| night < rings.ring_size)?;
  let leads_to = |ring: u32| {
    usize::try_from(u64::from(ring) * u64::from(rings.ring_size) + u64::from(night)).ok()
  };

  if place != night {
    return leads_to(ring);
  }

  if rings.ring_count > 1 {
    leads_to((ring + 1) % rings.ring_count)
  } else {
    None
  }
}
