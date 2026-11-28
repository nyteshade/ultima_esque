//! What a frame draws of the dungeon level the avatar is down in, and of the open world
//! when it is not.

use render::{Lamp, LitRoom, Living, LooseThing};

use crate::life::LifeRun;
use crate::lights::RoomLights;
use crate::window::below_frame::BelowFrame;

/// The lamps, the rooms and the living things of a frame seen from `camera` (meters east,
/// up and south): under the ground only the level's own torches shine, in the one room the
/// level is, and only its own vermin are alive, the level added to `loose` as a thing on
/// the map. Out in the world the land's lamps and rooms and everything alive in it.
pub(in crate::window) fn drawn_below<'frame>(
  below: Option<&'frame BelowFrame>,
  life: &'frame LifeRun<'_>,
  lights: &RoomLights,
  camera: [f64; 3],
  loose: &mut Vec<LooseThing>,
) -> (Vec<Lamp>, Vec<LitRoom>, &'frame [Living]) {
  match below {
    Some(below) => {
      loose.push(below.thing());

      (
        below.lamps().to_vec(),
        below.rooms().to_vec(),
        below.living(),
      )
    }
    None => (
      life.lamps(lights.lamps(), camera),
      lights.rooms().to_vec(),
      life.living(),
    ),
  }
}
