//! The words the readout names a building and its rooms by.

use models::{BuildingKind, RoomUse};
use rules::place_rule::path_of;

/// What joins the words of a kind's plain name (`town-house`).
const NAME_JOINER: char = '-';

/// What the readout puts between the words instead.
const WORD_SPACE: &str = " ";

/// A room's purpose as the readout names it, in the words of the browser version's room
/// titles where it has the room ("tap room", "kitchen"), plain words where it does not.
#[must_use]
pub fn room_word(purpose: RoomUse) -> &'static str {
  match purpose {
    RoomUse::Living => "living room",
    RoomUse::Bedroom => "bedroom",
    RoomUse::TapRoom => "tap room",
    RoomUse::CommonHall => "common hall",
    RoomUse::Dormitory => "dormitory",
    RoomUse::Shop => "shop",
    RoomUse::Store => "store room",
    RoomUse::Sanctum => "sanctum",
    RoomUse::GreatHall => "great hall",
    RoomUse::ThroneHall => "throne hall",
    RoomUse::MillRoom => "mill room",
    RoomUse::TowerFloor => "tower floor",
    RoomUse::LampRoom => "lamp room",
    RoomUse::Stable => "stable",
    RoomUse::GuardRoom => "guard room",
    RoomUse::Kitchen => "kitchen",
    RoomUse::Garret => "garret",
    RoomUse::Barn => "barn",
    RoomUse::Forge => "forge",
    RoomUse::Granary => "granary",
    RoomUse::Corridor => "passage",
    RoomUse::Chamber => "chamber",
    RoomUse::Workroom => "workroom",
    RoomUse::Buttery => "buttery",
    RoomUse::Pantry => "pantry",
    RoomUse::Nave => "nave",
    RoomUse::Vestry => "vestry",
    RoomUse::Antechamber => "antechamber",
    RoomUse::HayLoft => "hay loft",
    RoomUse::WindlassRoom => "windlass room",
  }
}

/// A building's kind as the readout names it: its plain name with spaces between the
/// words ("town house").
#[must_use]
pub fn building_words(kind: BuildingKind) -> String {
  kind.name().replace(NAME_JOINER, WORD_SPACE)
}

/// The way into the room the avatar is in, as the readout's `inside` line gives it:
/// "inn › tap room" (`rules::place_rule::path_of`, as the browser version's places give
/// theirs). Where the avatar is inside the walls but in no room, the way ends at the
/// building, as `pathOf` ends it.
#[must_use]
pub fn room_path(kind: BuildingKind, room: Option<RoomUse>) -> String {
  path_of(&[building_words(kind).as_str()], room.map(room_word))
}
