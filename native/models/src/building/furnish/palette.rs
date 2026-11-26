//! Colours of the cloth in a furnished room.

/// Colours a blanket or a rug may be. Same values as `BLANKETS` in
/// `renderer/interiors/rooms/cottage.js`.
pub(super) const BLANKETS: [[u8; 3]; 5] = [
  [0x8a, 0x3b, 0x34],
  [0x3f, 0x5f, 0x7a],
  [0x4a, 0x6a, 0x4a],
  [0x7a, 0x5a, 0x8a],
  [0xb0, 0x8a, 0x3a],
];

/// Colour of a soldier's blanket. Same value as the cots in
/// `renderer/interiors/rooms/barracks.js`.
pub(super) const GREY_BLANKET: [u8; 3] = [0x5a, 0x5f, 0x66];

/// Colour of a keep's livery: its rugs, banners and throne cloth. Same value as in
/// `renderer/interiors/rooms/great-hall.js`.
pub(super) const KEEP_BLUE: [u8; 3] = [0x2f, 0x4f, 0x6a];

/// Colour of a citadel's livery. Same value as the throne's default cloth in
/// `renderer/interiors/furniture/throne.js`.
pub(super) const CITADEL_RED: [u8; 3] = [0x6a, 0x2f, 0x3f];

/// Colour of cloth of gold. Same value as the gold banners in
/// `renderer/interiors/rooms/throne-hall.js`.
pub(super) const GOLD: [u8; 3] = [0xb8, 0x97, 0x3e];

/// Colour of a chapel's rug. Same value as in `renderer/interiors/rooms/sanctum.js`.
pub(super) const CHAPEL_TEAL: [u8; 3] = [0x3f, 0x6f, 0x7a];
