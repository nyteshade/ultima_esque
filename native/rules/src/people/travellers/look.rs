//! The colours travellers wear. What one traveller looks like is a
//! [`FigureLook`](crate::FigureLook), as every figure's look is.

/// What travellers wear, as red, green and blue bytes: each tunic and cloak is one of
/// these. Same values as `CLOAKS` in road-walkers.js (`#5a4a3a`, `#4a5a4a`, `#6a5a3a`,
/// `#3f4f6a`, `#7a4a3a`, `#55504a`).
pub const CLOAKS: [[u8; 3]; 6] = [
  [0x5a, 0x4a, 0x3a],
  [0x4a, 0x5a, 0x4a],
  [0x6a, 0x5a, 0x3a],
  [0x3f, 0x4f, 0x6a],
  [0x7a, 0x4a, 0x3a],
  [0x55, 0x50, 0x4a],
];

/// Colour of every traveller's hose. Same value as `HOSE` (`#4a3f34`).
pub const HOSE: [u8; 3] = [0x4a, 0x3f, 0x34];

/// A traveller's hair: dark, or grey. Same values as `HAIR` (`#2a2018`, `#8a8a8a`).
pub const HAIR: [[u8; 3]; 2] = [[0x2a, 0x20, 0x18], [0x8a, 0x8a, 0x8a]];
