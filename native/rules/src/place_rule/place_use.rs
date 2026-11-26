//! What pressing E does. Mirrors `useOf` in `renderer/place-rule.js`.

/// Where a door at hand leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorLeads {
  /// Back out to wherever the avatar came from: a door whose `to` is `null`.
  Out,
  /// Further in, to another place.
  In,
}

/// What pressing E does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceUse {
  /// Speak to the person at hand. `'speak'` in place-rule.js.
  Speak,
  /// Go through the door or the entrance into another place. `'enter'` there.
  Enter,
  /// Go back out the way the avatar came. `'leave'` there.
  Leave,
  /// Nothing is at hand. `'none'` there.
  Nothing,
}

impl PlaceUse {
  /// The act's name as place-rule.js spells it.
  pub fn id(self) -> &'static str {
    match self {
      Self::Speak => "speak",
      Self::Enter => "enter",
      Self::Leave => "leave",
      Self::Nothing => "none",
    }
  }
}

/// Says what pressing E does. `inside` is true inside a place and false out in the world.
/// Inside, `door` is where the door `door_at` found leads, if it found one, and `person`
/// whether `person_at` found someone; `air` is whether the state of the sky is known,
/// which what people say depends on, and without which nobody is spoken to. Out in the
/// world, `landmark` is whether `doorway_of` found an entrance.
pub fn place_use(
  inside: bool,
  door: Option<DoorLeads>,
  person: bool,
  air: bool,
  landmark: bool,
) -> PlaceUse {
  if !inside {
    return if landmark {
      PlaceUse::Enter
    } else {
      PlaceUse::Nothing
    };
  }

  if person && air {
    return PlaceUse::Speak;
  }

  match door {
    Some(DoorLeads::In) => PlaceUse::Enter,
    Some(DoorLeads::Out) => PlaceUse::Leave,
    None => PlaceUse::Nothing,
  }
}
