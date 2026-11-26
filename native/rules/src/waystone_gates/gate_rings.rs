//! Which waystones are joined in rings. Mirrors `gateRings` in
//! `renderer/waystone-gates.js`.

use world::Landmark;

/// Days in the moon's month, and so stones in a ring: what `gate_rings` is given for a
/// world that keeps the browser version's moon. Same value as `LUNAR_DAYS` in moon.js
/// and as [`crate::daylight::LUNAR_DAYS`], which holds it as the number the phase is
/// divided by; a test holds the two together.
pub const GATE_MONTH: u32 = 8;

/// The model of the landmarks that gates stand at. Same value as `GATE_MODEL` in
/// waystone-gates.js.
pub const GATE_MODEL: &str = "waystone";

/// One waystone. Mirrors the `GateStone` typedef in waystone-gates.js.
#[derive(Debug, Clone, PartialEq)]
pub struct GateStone {
  /// The stone's place in the manifest's list of landmarks.
  pub landmark: usize,
  /// What the stone is called.
  pub name: String,
  /// Across the map, in tiles.
  pub x: f64,
  /// Down the map, in tiles.
  pub y: f64,
  /// Which ring the stone belongs to, from 0; `None` for a stone left over, which has no
  /// gate (-1 in the JavaScript).
  pub ring: Option<u32>,
  /// Its place in its ring, from 0; `None` for a stone left over.
  pub place: Option<u32>,
}

/// The world's waystones, joined in rings. Mirrors the `GateRings` typedef in
/// waystone-gates.js.
#[derive(Debug, Clone, PartialEq)]
pub struct GateRings {
  /// Every waystone, in the order of their numbers.
  pub stones: Vec<GateStone>,
  /// Stones in a ring: the days of the moon's month.
  pub ring_size: u32,
  /// How many whole rings there are.
  pub ring_count: u32,
}

/// The number a landmark's name ends in, such as the 12 of "Waystone 12", or infinity
/// for a name with none, so that such stones come last. Spaces after the number are
/// passed over.
fn stone_number(name: &str) -> f64 {
  let trimmed = name.trim_end();
  let digits = trimmed.bytes().rev().take_while(u8::is_ascii_digit).count();

  trimmed
    .get(trimmed.len() - digits..)
    .filter(|number| !number.is_empty())
    .and_then(|number| number.parse().ok())
    .unwrap_or(f64::INFINITY)
}

/// Joins the world's waystones in rings, one stone for each night of the moon's month.
///
/// The stones are taken in the order of the numbers their names end in (those with no
/// number last, and equal numbers in the manifest's order), and each run of `month` of
/// them is a ring. A world whose count of stones is no multiple of the month has stones
/// left over after the last whole ring: they have no gate. `month` is the days in the
/// moon's month, `LUNAR_DAYS` in moon.js; a month of no days makes no rings.
pub fn gate_rings(landmarks: &[Landmark], month: u32) -> GateRings {
  let mut found: Vec<(usize, &Landmark, f64)> = landmarks
    .iter()
    .enumerate()
    .filter(|(_, landmark)| landmark.model == GATE_MODEL)
    .map(|(index, landmark)| (index, landmark, stone_number(&landmark.name)))
    .collect();

  // A stable sort, as JavaScript's is: equal numbers keep the manifest's order.
  found.sort_by(|a, b| a.2.total_cmp(&b.2));

  let ring_count = u32::try_from(found.len())
    .unwrap_or(u32::MAX)
    .checked_div(month)
    .unwrap_or(0);
  let ringed = u64::from(ring_count) * u64::from(month);
  let stones = found
    .into_iter()
    .zip(0_u32..)
    .map(|((index, landmark, _), order)| {
      let in_a_ring = u64::from(order) < ringed;

      GateStone {
        landmark: index,
        name: landmark.name.clone(),
        x: landmark.x,
        y: landmark.y,
        ring: in_a_ring.then(|| order / month),
        place: in_a_ring.then(|| order % month),
      }
    })
    .collect();

  GateRings {
    stones,
    ring_size: month,
    ring_count,
  }
}
