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
  /// A bar counter with a plank top, a panelled front and a shelf of mugs behind, its
  /// length along x, served from the north side.
  BarCounter {
    /// Length along x.
    width: f64,
  },
  /// A cask lying on a stillage with a tap in its south head.
  CaskStillage,
  /// A settle: a bench with a high boarded back to the north and boarded ends.
  Settle {
    /// Length along x.
    width: f64,
  },
  /// A joined chair, facing south.
  Chair,
  /// An aumbry: a tall cupboard with two doors, its back to the north.
  Cupboard,
  /// A staved bucket of water with a rope bail.
  Bucket,
  /// A ladder leaning on the wall to the north.
  Ladder {
    /// How high up the wall it reaches.
    height: f64,
  },
  /// A straw pallet on the floor, its head to the north.
  Pallet {
    /// Colour of the blanket.
    blanket: [u8; 3],
  },
  /// A dresser: a board on legs with a pot shelf under it and a rack of plates over
  /// it, its back to the north.
  Dresser,
  /// A woven hanging on the wall behind it (to the north), hung from a rod.
  Tapestry {
    /// Width of the cloth along x.
    width: f64,
    /// How far the cloth hangs down from its rod.
    drop: f64,
    /// Height of the rod above the floor.
    top: f64,
    /// Colour of the field.
    color: [u8; 3],
    /// Colour of the border and the bands woven across the field.
    border: [u8; 3],
  },
  /// A double bed with a tall headboard at its north end.
  DoubleBed {
    /// Colour of the blanket.
    blanket: [u8; 3],
  },
  /// A bunk: two beds one over the other, heads to the north.
  BunkBed {
    /// Colour of the blankets.
    blanket: [u8; 3],
  },
  /// A box bed: a bed shut in a panelled box along the wall to the north, open to the
  /// south.
  BoxBed {
    /// Colour of the blanket.
    blanket: [u8; 3],
    /// Colour of the curtain.
    curtain: [u8; 3],
  },
  /// A rocking cradle, its hooded head to the north.
  Cradle {
    /// Colour of the blanket.
    blanket: [u8; 3],
  },
  /// A washstand with a basin, a ewer and a towel, its back to the north.
  Washstand,
  /// A sloped writing desk, its back to the north, with a stool on its south side.
  WritingDesk,
  /// A long trestle table for a hall, its length along x.
  LongTable {
    /// Length along x.
    length: f64,
  },
  /// A high table under a white cloth, its length along x, its diners along its north
  /// side facing south.
  HighTable {
    /// Length along x.
    width: f64,
  },
  /// A pew: a church bench with a back, its sitters facing south.
  Pew {
    /// Length along x.
    width: f64,
  },
  /// A lectern with an open book; its reader stands on its south side.
  Lectern,
  /// An eight-sided stone font holding water.
  Font,
  /// A standing iron candlestick with a thick candle burning on it.
  CandleStand,
  /// A wheel of candles hung from the roof. Its foot is the wheel's underside and its
  /// extent's height reaches the roof: lift it until its top meets the ceiling.
  Chandelier {
    /// Length of the single chain from the gathering ring up to the roof.
    chain: f64,
  },
  /// A rail of pegs on the wall behind it (to the north), with a cloak on one peg.
  CoatPegs {
    /// Length of the rail along x.
    width: f64,
    /// Colour of the cloak.
    cloak: [u8; 3],
  },
  /// A kitchen work table with a chopping block, a loaf, a bowl and a jug on it.
  WorkTable,
  /// A great spinning wheel on its bench, its length along x, the wheel at its west
  /// end.
  SpinningWheel,
  /// A weaver's treadle loom; the weaver sits at its south side.
  Loom {
    /// Colour of the cloth being woven.
    weave: [u8; 3],
  },
  /// A broad staved wash tub full of water.
  WashTub,
  /// A besom and the fire irons leaning on the wall to the north.
  FireTools,
  /// A plunge churn with its dasher.
  ButterChurn,
  /// A stack of split firewood, its cut ends to the south.
  Firewood,
  /// The boarded partition between two stalls, its length along x, its tall head post
  /// at its west end.
  StallPartition {
    /// Length along x.
    length: f64,
  },
  /// A manger with a rack of hay over it, on the wall to the north.
  HayRack,
  /// A saddle on its rack and a bridle on its peg, on the wall to the north.
  TackPegs,
  /// An anvil on its block, its horn to the west.
  Anvil,
  /// A smith's forge against the wall to the north: a raised hearth under a hood.
  Forge {
    /// Height the hood rises to: the ceiling.
    height: f64,
  },
  /// A smith's great bellows on its frame, its nozzle to the west.
  Bellows,
  /// A stone quenching trough full of water, its length along x.
  QuenchTrough,
  /// A rack of hammers and tongs on the wall behind it (to the north).
  ToolRack,
  /// A cooking hearth against a wall: a fireplace with a crane, a hanging pot and a
  /// spit.
  CookingHearth {
    /// Width of the breast.
    width: f64,
    /// Height the breast rises to: the ceiling.
    height: f64,
  },
  /// A records chest: a flat-lidded strongbox with two locks, rolls lying on it.
  RecordsChest,
  /// A stack of six full sacks, their ends to the south.
  SackStack,
  /// A grain ark: a boarded bin with a sloping lid, its back to the north.
  GrainBin,
  /// A windlass: a drum of rope on two posts with a crank at each end, its drum lying
  /// along x.
  Windlass,
  /// A harness of plate and mail with its helm, on a wooden stand, facing south.
  ArmourStand,
  /// A dais: a low boarded platform of two steps, its back to the north, for the high
  /// table or a throne to stand on. It lies on the floor and is walked over
  /// ([`crate::Standing::Flat`]): it blocks nobody and nothing. Stand other pieces ON
  /// it by lifting them by its extent's height; its upper deck is the whole footprint
  /// less a 0.3 m tread along the south side and at the east and west ends.
  Dais {
    /// Size along x.
    width: f64,
    /// Size along z.
    depth: f64,
  },
}
