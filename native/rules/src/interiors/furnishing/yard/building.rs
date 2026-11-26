//! A building in an open-air place. Mirrors `renderer/interiors/yard/building.js`.

use crate::interiors::furnishing::{Collider, Door, Item, Made, Point};
use crate::interiors::{PlaceKey, PlaceKind};
use world::js_number::{min, round, to_int32};
use world::rng::hash_ints;

/// How high the ridge of a pitched roof rises above the eaves, as a share of the
/// building's shorter side. Same value as in building.js.
const PITCHED_RISE: f64 = 0.5;

/// The same for a nearly flat roof, as in dry country. Same value as in building.js.
const FLAT_RISE: f64 = 0.1;

/// How finely a building's place is told apart for what sets it apart from its
/// neighbours: in tenths of a meter. Same value as in building.js.
const PLACE_GRAIN: f64 = 10.0;

/// What a building's place is hashed with to decide its lean-to, porch and framing.
/// Same value as in building.js.
const QUIRK_SALT: i32 = 77;

/// A building must be wider than this, in meters, to have a lean-to. Same value as in
/// building.js.
const LEAN_TO_OVER: f64 = 5.0;

/// How far a lean-to widens the ground a building takes, to its side, in meters, by
/// half. Same value as in building.js.
const LEAN_TO: f64 = 0.75;

/// Where the chimney stands, as shares of the building's width and depth from its
/// middle. Same values as in building.js.
const CHIMNEY_ACROSS: f64 = 0.22;
/// See [`CHIMNEY_ACROSS`].
const CHIMNEY_BACK: f64 = 0.12;

/// How far above the ridge smoke leaves the chimney, in meters. Same value as in
/// building.js.
const SMOKE_ABOVE: f64 = 1.4;

/// How far in front of the door the avatar stands to use it, in meters. Same value as in
/// building.js.
const DOORSTEP: f64 = 1.0;

/// How near the doorstep the avatar must be to use the door, in meters. Same value as in
/// building.js.
const DOOR_REACH: f64 = 1.7;

/// How a building is told apart from another of the same size at the same place: its
/// width in hundredths of a meter goes into its seed. Same value as in building.js.
const WIDTH_GRAIN: f64 = 100.0;

/// What a building with no label is called. Same value as in building.js.
const DEFAULT_LABEL: &str = "house";

/// What a building is like. Mirrors the `look` of `building` in building.js; whatever is
/// `None` is the JavaScript default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuildingLook {
  /// The kind of place the door opens into; `None` for a building that can't be entered.
  pub to: Option<PlaceKind>,
  /// What the building is called on its door's prompt.
  pub label: Option<&'static str>,
  /// Wall colour.
  pub wall: Option<&'static str>,
  /// Roof colour.
  pub roof: Option<&'static str>,
  /// True for a building of planks instead of stone.
  pub timber: Option<bool>,
  /// True for a nearly flat roof.
  pub flat: Option<bool>,
  /// Colour of a painted board hung by the door, as an inn has.
  pub sign: Option<&'static str>,
}

/// A building: walls under a gabled roof with a chimney and a door on its south face.
/// `x` and `z` are its middle, `w`, `d` and `h` its width, depth and the height of its
/// eaves, all in meters. Its door, if it leads anywhere, opens into a place of its own,
/// seeded by where the building stands and how wide it is.
pub fn building(x: f64, z: f64, w: f64, d: f64, h: f64, look: BuildingLook) -> Item {
  let flat = look.flat.unwrap_or(false);
  let rise = min(w, d) * if flat { FLAT_RISE } else { PITCHED_RISE };
  let place = [
    to_int32(round(x * PLACE_GRAIN)),
    to_int32(round(z * PLACE_GRAIN)),
  ];
  let quirk = hash_ints(&[place[0], place[1], QUIRK_SALT]);
  let lean = if !flat && w > LEAN_TO_OVER && quirk % 5 < 2 {
    if quirk.is_multiple_of(2) { 1.0 } else { -1.0 }
  } else {
    0.0
  };
  let door = look.to.map(|kind| Door {
    x,
    z: z + d / 2.0 + DOORSTEP,
    r: DOOR_REACH,
    to: Some(PlaceKey::Planned {
      kind,
      seed: Some(hash_ints(&[
        place[0],
        place[1],
        to_int32(round(w * WIDTH_GRAIN)),
      ])),
      climate: None,
    }),
    label: format!("enter the {}", look.label.unwrap_or(DEFAULT_LABEL)),
  });
  let made = Made::Building {
    x,
    z,
    w,
    d,
    h,
    look,
  };

  Item {
    collider: Some(Collider {
      h: Some(h + rise),
      ..Collider::new(
        x + lean * LEAN_TO,
        z,
        w / 2.0 + f64::abs(lean) * LEAN_TO,
        d / 2.0,
      )
    }),
    smoke: Some(Point::new(
      x + w * CHIMNEY_ACROSS,
      h + rise + SMOKE_ABOVE,
      z - d * CHIMNEY_BACK,
    )),
    door,
    ..Item::bare(made)
  }
}
