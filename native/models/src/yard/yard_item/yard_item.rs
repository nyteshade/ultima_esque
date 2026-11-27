//! Every thing that stands in a yard.

use super::super::hedge_growth::HedgeGrowth;

/// One thing that stands in a street, a green or a castle yard, with the measures that
/// vary, in metres. Colours are three sRGB bytes. Each is built with its middle over the
/// origin, standing on y = 0, its front to the south.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum YardItem {
  /// A stone well under a small roof, with a windlass.
  Well,
  /// A fountain in a round basin.
  Fountain,
  /// A market stall under an awning, served from its north side.
  Stall {
    /// Colour of the awning.
    awning: [u8; 3],
  },
  /// A two-wheeled cart, its shafts to the south.
  Cart,
  /// A street lamp on a post.
  Lamp,
  /// A post-and-rail fence running along x.
  Fence {
    /// Its length.
    length: f64,
  },
  /// A hedge: clipped, or a field's hedgerow.
  Hedge {
    /// Its size along x.
    width: f64,
    /// Its size along z.
    depth: f64,
    /// How it has grown.
    growth: HedgeGrowth,
  },
  /// A stretch of paving, level with the ground.
  Paving {
    /// Its size along x.
    width: f64,
    /// Its size along z.
    depth: f64,
    /// Colour of the stones.
    color: [u8; 3],
  },
  /// A fenced vegetable plot.
  Plot {
    /// Its size along x.
    width: f64,
    /// Its size along z.
    depth: f64,
  },
  /// A washing line between two poles, running along x.
  Washing {
    /// Its length.
    length: f64,
  },
  /// A stack of split firewood.
  Woodpile,
  /// A bench to sit on, with or without a back.
  Seat {
    /// True for a bench with a back.
    backed: bool,
  },
  /// A stone statue on a pedestal.
  Statue,
  /// A stone water trough hewn from one block, for the beasts of a yard.
  Trough,
  /// A long stone horse trough raised on bearers, its rim at a horse's chest.
  HorseTrough,
  /// Three stone steps to climb into the saddle from, rising from the south.
  MountingBlock,
  /// A rail between two posts to tie horses to, running along x.
  HitchingRail,
  /// A two-wheeled hand cart with a flat bed, its handles to the north.
  HandCart,
  /// A wooden wheelbarrow set down on its legs, its wheel to the south.
  Wheelbarrow,
  /// A coursed stone boundary wall with a coping, running along x.
  BoundaryWall {
    /// Its length.
    length: f64,
  },
  /// A flagpole in a stone socket, its banner flying to the east.
  Flagpole {
    /// Colour of the banner.
    banner: [u8; 3],
  },
  /// A village pond: shallow water in a muddy margin, reeded on its north side. It
  /// lies level with the ground and is walked through.
  Pond {
    /// Its size along x.
    width: f64,
    /// Its size along z.
    depth: f64,
  },
  /// A kitchen-garden bed of cabbages, its rows running along x.
  CabbageBed,
  /// A fence of woven wattle hurdles, running along x.
  Hurdle {
    /// Its length.
    length: f64,
  },
  /// A paling fence of pointed pales, running along x, the pales on its south side.
  Paling {
    /// Its length.
    length: f64,
  },
  /// A five-barred field gate, shut, between two posts, running along x.
  FieldGate,
  /// A chopping block with an axe struck in it and split logs lying round.
  ChoppingBlock,
  /// A sawhorse with a log in its crutch, the log lying along x.
  Sawhorse,
  /// A pole ladder leaning to the north, to stand against a wall or a rick.
  Ladder {
    /// How high its top reaches.
    height: f64,
  },
  /// A roofed gateway of oak on low stone walls, its leaves open; the way through runs
  /// north and south.
  LychGate,
  /// The village stocks, their boards along x and the bench to the north.
  Stocks,
  /// A notice board on two posts under a little roof, facing south.
  NoticeBoard,
  /// A painted sign on an iron bracket: the bracket fixes to a wall at z = 0 and
  /// stands out to the south, 3.2 m up; the board faces east and west.
  HangingSign {
    /// Colour of the board.
    board: [u8; 3],
    /// Colour of the device painted on it.
    emblem: [u8; 3],
  },
  /// Barrels stacked: three on end, one laid across them and one on its side.
  Barrels,
  /// Wooden crates stacked two and three high.
  Crates,
  /// Full sacks: some stood on end, some laid in a pile.
  Sacks,
  /// A pyramid of stone shot for siege engines, in a timber kerb.
  StoneShot,
  /// A round hay rick with a thatched top.
  HayRick,
  /// A hay rack on legs, filled with hay, its length along x.
  HayRack,
  /// A farmyard dung heap with a fork stuck in it.
  DungHeap,
  /// A stone market cross on four round steps.
  MarketCross,
  /// A village pump over a stone sink, its spout to the south.
  Pump,
  /// A round stone cistern of rainwater, half covered with boards.
  Cistern,
  /// A dished stone drain channel running along x, level with the street and walked
  /// over.
  Kennel {
    /// Its length.
    length: f64,
  },
  /// A straight stone stair climbing from west to east against a wall on its north
  /// side, with a parapet on the south: the way up to a curtain wall's walk.
  WallStair {
    /// How high it climbs.
    height: f64,
    /// Its width between the wall and the parapet.
    width: f64,
  },
  /// A straw beehive (a skep) on a stool, its flight hole to the south.
  Beehive,
  /// A boarded hen coop on legs, its pop-hole and ramp to the south.
  HenCoop,
  /// A stone pig sty: the house to the north, its walled yard to the south.
  PigSty,
  /// A boarded dovecote on a tall post.
  Dovecote,
  /// A grindstone in a timber frame, its crank to the south.
  Grindstone,
  /// Four stakes and rails round the origin, to guard a young tree planted there.
  TreeGuard,
  /// A six-sided bench built round the origin, for a tree up to 0.75 m through.
  TreeBench,
  /// A kitchen-garden bed of leeks, its rows running along x.
  LeekBed,
  /// A kitchen-garden bed of climbing beans on crossed poles, the row along x.
  BeanRows,
  /// An iron fire basket on a pole, burning.
  Cresset,
  /// A tilt-yard quintain: a post with a turning arm, a shield and a sandbag.
  Quintain,
  /// A straw archery butt on a stand, its painted face to the south.
  ArcheryButt,
  /// A pell: a hacked practice post with a wooden sword leaning on it.
  Pell,
  /// A patch of bare, beaten earth with a worn, irregular edge: level with the ground
  /// and walked over.
  TroddenEarth {
    /// Its size along x.
    width: f64,
    /// Its size along z.
    depth: f64,
  },
}

impl YardItem {
  /// A stretch of a field's hedgerow `length` metres long and `thick` metres through,
  /// which the rule (`rules::hedge_runs`) says has grown `tall` metres high.
  #[must_use]
  pub fn field_hedge(length: f64, thick: f64, tall: f64) -> Self {
    Self::Hedge {
      width: length,
      depth: thick,
      growth: HedgeGrowth::of_field(tall),
    }
  }
}
