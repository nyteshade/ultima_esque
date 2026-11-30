//! What a building is made of.

use crate::mesh::{Paint, Surface};

/// How a building's walls are built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallBuild {
  /// Coursed stone, plastered inside.
  Stone,
  /// Limewashed daub panels in a dark timber frame: corner posts and wall plates show.
  Framed,
  /// Planks or logs, inside and out.
  Timber,
  /// Sun-dried mud brick, rendered smooth.
  MudBrick,
  /// Fired brick, laid fair-faced and plastered inside.
  Brick,
}

/// The paints a building is finished in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Materials {
  /// How the walls are built.
  pub build: WallBuild,
  /// The outside of the walls.
  pub wall: Paint,
  /// The footing the walls stand on.
  pub plinth: Paint,
  /// The inside of the walls.
  pub plaster: Paint,
  /// The dressed stone round openings: reveals, sills, thresholds.
  pub dressing: Paint,
  /// The ground floor: stone flags or boards laid under cover ([`Surface::FlagFloor`] or
  /// [`Surface::BoardFloor`]).
  pub floor: Paint,
  /// The boards of the upper floors, stairs and ceilings and of a roof's deck, all under
  /// cover ([`Surface::BoardFloor`]).
  pub boards: Paint,
  /// Structural timber: frames, beams, rafters, joists.
  pub timber: Paint,
  /// The roof covering.
  pub roof: Paint,
  /// Door leaves and shutters.
  pub door: Paint,
  /// Window frames.
  pub joinery: Paint,
  /// The chimney stack.
  pub stack: Paint,
  /// Ironwork: hinges, latches, brackets.
  pub iron: Paint,
}

/// Colour of a stone footing. Same value as the footing in
/// `renderer/interiors/yard/building.js`.
const PLINTH: [u8; 3] = [0x7d, 0x77, 0x6c];

/// Colour of limewashed plaster inside a house: the browser version's indoor daylight
/// pane colour `#dfeaf5` warmed toward its cottage wall `#d8cdb4`.
const PLASTER: [u8; 3] = [0xe2, 0xdb, 0xc8];

/// Colour of dressed stone sills and thresholds. Same value as the sill in
/// `renderer/interiors/window.js`.
const DRESSING: [u8; 3] = [0xb9, 0xb3, 0xa6];

/// Colour of a plank floor. Same value as the cottage floor in
/// `renderer/interiors/rooms/cottage.js`.
const PLANK_FLOOR: [u8; 3] = [0x7d, 0x6a, 0x4c];

/// Colour of a flagstone floor. Same value as the barracks floor in
/// `renderer/interiors/rooms/barracks.js`.
const FLAG_FLOOR: [u8; 3] = [0x6f, 0x65, 0x57];

/// Colour of structural timber. Same value as `beam` in
/// `renderer/interiors/yard/building.js`.
const TIMBER: [u8; 3] = [0x4a, 0x35, 0x26];

/// Colour of a door that opens. Same value as the door leaf in
/// `renderer/interiors/yard/building.js`.
const DOOR: [u8; 3] = [0x6b, 0x4a, 0x2e];

/// Colour of window frames. Same value as `timber` in `renderer/interiors/window.js`.
const JOINERY: [u8; 3] = [0x5a, 0x43, 0x30];

/// Colour of a chimney stack. Same value as the chimney in
/// `renderer/interiors/yard/building.js`.
const STACK: [u8; 3] = [0x8a, 0x83, 0x78];

/// Colour of black ironwork. Same value as the latch in
/// `renderer/interiors/yard/building.js`.
const IRON: [u8; 3] = [0x2b, 0x26, 0x22];

/// How far stone and old plaster wander in colour from block to block, as a share.
const WALL_MOTTLE: f64 = 0.06;

impl Materials {
  /// The paints of a building with walls of colour `wall` built as `build`, under a roof
  /// of colour `roof` covered with `cover`. Colours are three sRGB bytes, as the browser
  /// version's palettes are written. `flagged` gives the ground floor stone flags
  /// instead of planks.
  #[must_use]
  pub fn new(
    build: WallBuild,
    wall: [u8; 3],
    roof: [u8; 3],
    cover: Surface,
    flagged: bool,
  ) -> Self {
    let wooden = build == WallBuild::Timber;
    let outside = match build {
      WallBuild::Stone => Surface::Masonry,
      WallBuild::Timber => Surface::Planking,
      WallBuild::Framed | WallBuild::MudBrick => Surface::Plaster,
      WallBuild::Brick => Surface::Brick,
    };

    Self {
      build,
      wall: Paint::new(wall, outside).mottled(WALL_MOTTLE),
      plinth: Paint::new(PLINTH, Surface::Stone).mottled(WALL_MOTTLE),
      plaster: if wooden {
        Paint::new(wall, Surface::Planking)
      } else {
        Paint::new(PLASTER, Surface::Plaster)
      },
      dressing: Paint::new(DRESSING, Surface::Stone),
      floor: if flagged {
        Paint::new(FLAG_FLOOR, Surface::FlagFloor).mottled(WALL_MOTTLE)
      } else {
        Paint::new(PLANK_FLOOR, Surface::BoardFloor)
      },
      boards: Paint::new(PLANK_FLOOR, Surface::BoardFloor),
      timber: Paint::new(TIMBER, Surface::Wood),
      // A shingled roof drawn whole shows its courses of shingles as planking does.
      roof: Paint::new(
        roof,
        if cover == Surface::Wood {
          Surface::Planking
        } else {
          cover
        },
      )
      .mottled(WALL_MOTTLE),
      door: Paint::new(DOOR, Surface::Wood),
      joinery: Paint::new(JOINERY, Surface::Wood),
      stack: Paint::new(STACK, Surface::Masonry).mottled(WALL_MOTTLE),
      iron: Paint::new(IRON, Surface::Metal),
    }
  }
}

/// The paint of a stone, a brick, a tile or a board laid as a piece of its own, from
/// `paint`, that of the wall, the stack, the roof or the floor it is laid in. A wall, a
/// roof or a floor drawn whole takes its courses and joints from its grain
/// (`Surface::Masonry`, `Surface::Brick`, `Surface::Tile`, and the seams of
/// `Surface::Planking` and `Surface::BoardFloor`); a piece laid on its own has real joints
/// round it already, and that grain would lay a second set across it, out of line with
/// the first. So a laid stone, brick, slate or tile takes the grain of stone in one piece,
/// a laid board or shingle that of one piece of wood, and anything else keeps its own.
#[must_use]
pub(super) fn laid_block(paint: &Paint) -> Paint {
  match paint.surface {
    Surface::Masonry | Surface::Brick | Surface::Tile => paint.on(Surface::Stone),
    Surface::Planking | Surface::BoardFloor => paint.on(Surface::Wood),
    _ => *paint,
  }
}
