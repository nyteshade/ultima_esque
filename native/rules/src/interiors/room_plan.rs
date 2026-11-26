//! The plan of one place.

use super::furnishing::{Collider, Item};

/// The plan of one place that isn't generated: its size and everything in it. Mirrors
/// the `RoomPlan` typedef in `renderer/interiors/interior.js`. The place is centred on
/// the origin with its door or gate in the wall at positive z; lengths are in meters and
/// colours `#rrggbb`.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomPlan {
  /// What the HUD calls the place.
  pub title: &'static str,
  /// True for an open-air place such as a town, lit by the sun and ringed by a wall with
  /// a gate. Otherwise it is a roofed room with a door.
  pub outdoor: bool,
  /// Width along x.
  pub w: f64,
  /// Depth along z.
  pub d: f64,
  /// Wall height.
  pub h: f64,
  /// Wall colour.
  pub wall: &'static str,
  /// Floor or ground colour.
  pub floor: &'static str,
  /// True for a room floored with timber planks.
  pub planks: bool,
  /// True for an open-air place where no grass grows.
  pub bare: bool,
  /// True for a place cold enough that rain falls as snow.
  pub cold: bool,
  /// True for an open-air place with hens and sheep.
  pub livestock: bool,
  /// Everything in the place.
  pub items: Vec<Item>,
}

impl RoomPlan {
  /// The floor every item of the plan takes up, in the plan's order: what the avatar
  /// walks round. A person's is among them, and is narrowed to nothing while they are
  /// away (`ResidentDays::clear_the_floor`).
  pub fn colliders(&self) -> Vec<Collider> {
    self.items.iter().filter_map(|item| item.collider).collect()
  }
}
