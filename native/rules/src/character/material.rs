//! What the parts of the figure are made of.

/// What a part is made of: its colour and how rough it is to light. The traveller's own
/// materials from `createCharacter` and the kit's from `createAvatar`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
  /// Face, neck, forearms and hands.
  Skin,
  /// Hair.
  Hair,
  /// The tunic: torso and upper arms.
  Tunic,
  /// The hose: both legs.
  Hose,
  /// Dark leather: boots, belt, eyes and mouth.
  Leather,
  /// The cloak.
  Cloak,
  /// Lighter leather: the satchel and the lantern's cap.
  KitLeather,
  /// The lantern's glass by day. (It glows from dusk till dawn in the browser version;
  /// that light comes with phase 3.)
  LampGlass,
}

impl Material {
  /// The colour as three sRGB bytes. Same values as the traveller's palette in
  /// character.js, `leather` in avatar.js and `DAY` in `renderer/models/glass.js`.
  #[must_use]
  pub fn color(self) -> [u8; 3] {
    match self {
      Self::Skin => [0xd9, 0xa0, 0x7a],
      Self::Hair => [0x4a, 0x33, 0x24],
      Self::Tunic => [0x3f, 0x6b, 0x8a],
      Self::Hose => [0x5a, 0x4a, 0x3a],
      Self::Leather => [0x3a, 0x2a, 0x1e],
      Self::Cloak => [0x6a, 0x2f, 0x3f],
      Self::KitLeather => [0x6a, 0x4a, 0x2e],
      Self::LampGlass => [0x27, 0x38, 0x4a],
    }
  }

  /// How rough the material is to light, 0–1: 0 a mirror, 1 matt. Same values as the
  /// `roughness` of each `MeshStandardMaterial` in character.js, of `leather` in avatar.js
  /// and of `lampGlass` in `renderer/models/glass.js`.
  #[must_use]
  pub fn roughness(self) -> f64 {
    match self {
      Self::Skin => 0.8,
      Self::Tunic => 0.85,
      Self::Hair | Self::Hose | Self::Cloak | Self::KitLeather => 0.9,
      Self::Leather => 0.7,
      Self::LampGlass => 0.25,
    }
  }
}
