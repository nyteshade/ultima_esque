//! Every piece of furniture there is.

/// One piece of furniture, with the measures that vary from one to the next, in metres.
/// Colours are three sRGB bytes. A piece is built with its middle over the origin,
/// standing on y = 0, its front to the south (+z) and its back to the north: a hearth's
/// mouth, a throne's seat and a shelf's open side all face +z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Piece {
  /// A stone fireplace with its chimney breast, built against a wall.
  Hearth {
    /// Width of the breast.
    width: f64,
    /// Height the breast rises to: the ceiling.
    height: f64,
  },
  /// A trestle table.
  Table {
    /// Length along x.
    width: f64,
    /// Depth along z.
    depth: f64,
  },
  /// A backless bench, its length along x.
  Bench {
    /// Length along x.
    width: f64,
  },
  /// A three-legged stool.
  Stool,
  /// A single bed with a headboard at its north end.
  Bed {
    /// Colour of the blanket.
    blanket: [u8; 3],
  },
  /// A barrel standing on end.
  Barrel,
  /// A wooden crate.
  Crate {
    /// Its side.
    side: f64,
  },
  /// A shop or tavern counter, its length along x, served from the north side.
  Counter {
    /// Length along x.
    width: f64,
  },
  /// A set of shelves with goods on them, its back to the north.
  Shelves,
  /// A rug.
  Rug {
    /// Size along x.
    width: f64,
    /// Size along z.
    depth: f64,
    /// Its main colour.
    color: [u8; 3],
  },
  /// A candle in a dish, to stand on a table.
  Candle,
  /// A plate, a mug and a loaf, to stand on a table.
  Tableware,
  /// A high-backed throne on a stone dais.
  Throne {
    /// Colour of its cloth.
    color: [u8; 3],
  },
  /// A round stone pillar with a square base and cap, floor to ceiling.
  Pillar {
    /// Its height.
    height: f64,
    /// Its radius.
    radius: f64,
  },
  /// A stone altar with a glowing crystal over it.
  Altar,
  /// A rack of spears and shields, its back to the north.
  Rack,
  /// An iron brazier with a fire in it.
  Brazier,
  /// A torch in an iron bracket, hung on a wall behind it (to the north).
  Sconce {
    /// True when it burns.
    lit: bool,
  },
  /// A cloth banner hung from a pole on the wall behind it.
  Banner {
    /// Colour of the cloth.
    color: [u8; 3],
  },
  /// A stone tomb chest, its length along z.
  Tomb,
  /// A scatter of old bones.
  Bones,
  /// A fallen boulder.
  Boulder,
  /// A stalagmite.
  Stalagmite,
  /// A clump of pale cave mushrooms.
  Mushrooms,
  /// An iron-bound chest.
  Chest,
  /// A full sack of grain or flour.
  Sack,
  /// A pair of millstones in their wooden casing, with the hopper over them.
  Millstones,
  /// A manger: a long wooden trough on legs, its length along x.
  Trough,
  /// A heap of loose hay.
  HayPile,
  /// The great lamp of a lighthouse on its pedestal.
  Lantern,
}
