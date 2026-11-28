//! One of each yard thing, for the catalog and for sweeps.

use super::super::hedge_growth::HedgeGrowth;
use super::yard_item::YardItem;

impl YardItem {
  /// One of each at a usual size, for lists and sweeps.
  pub const SAMPLES: [Self; 64] = [
    Self::Well,
    Self::Fountain,
    Self::Stall {
      awning: [0xb5, 0x48, 0x3a],
    },
    Self::Cart,
    Self::Lamp,
    Self::Fence { length: 12.0 },
    Self::Hedge {
      width: 14.0,
      depth: 1.2,
      growth: HedgeGrowth::Clipped,
    },
    // A field's hedgerow, one tile long, as the rule lays it: one at each of the five
    // heights it is built at, plain, with a gap, with a tall hawthorn and with a tree.
    Self::Hedge {
      width: 10.0,
      depth: 1.3,
      growth: HedgeGrowth::Grown {
        stretch: 0,
        height: 6,
      },
    },
    Self::Hedge {
      width: 10.0,
      depth: 1.3,
      growth: HedgeGrowth::Grown {
        stretch: 2,
        height: 7,
      },
    },
    Self::Hedge {
      width: 10.0,
      depth: 1.3,
      growth: HedgeGrowth::Grown {
        stretch: 6,
        height: 8,
      },
    },
    Self::Hedge {
      width: 10.0,
      depth: 1.3,
      growth: HedgeGrowth::Grown {
        stretch: 4,
        height: 9,
      },
    },
    Self::Hedge {
      width: 10.0,
      depth: 1.3,
      growth: HedgeGrowth::Grown {
        stretch: 0,
        height: 10,
      },
    },
    Self::Paving {
      width: 9.0,
      depth: 12.0,
      color: [0xa8, 0x9a, 0x78],
    },
    Self::Plot {
      width: 7.0,
      depth: 5.0,
    },
    Self::Washing { length: 5.0 },
    Self::Woodpile,
    Self::Seat { backed: true },
    Self::Statue,
    Self::Trough,
    Self::HorseTrough,
    Self::MountingBlock,
    Self::HitchingRail,
    Self::HandCart,
    Self::Wheelbarrow,
    Self::BoundaryWall { length: 12.0 },
    Self::Flagpole {
      banner: [0x8a, 0x2a, 0x2a],
    },
    Self::Pond {
      width: 9.0,
      depth: 7.0,
    },
    Self::CabbageBed,
    Self::Hurdle { length: 9.0 },
    Self::Paling { length: 9.6 },
    Self::FieldGate,
    Self::ChoppingBlock,
    Self::Sawhorse,
    Self::Ladder { height: 4.0 },
    Self::LychGate,
    Self::Stocks,
    Self::NoticeBoard,
    Self::HangingSign {
      board: [0x2f, 0x4a, 0x38],
      emblem: [0xd8, 0xb0, 0x40],
    },
    Self::Barrels,
    Self::Crates,
    Self::Sacks,
    Self::StoneShot,
    Self::HayRick,
    Self::HayRack,
    Self::DungHeap,
    Self::MarketCross,
    Self::Pump,
    Self::Cistern,
    Self::Kennel { length: 9.0 },
    Self::WallStair {
      height: 5.0,
      width: 1.2,
    },
    Self::Beehive,
    Self::HenCoop,
    Self::PigSty,
    Self::Dovecote,
    Self::Grindstone,
    Self::TreeGuard,
    Self::TreeBench,
    Self::LeekBed,
    Self::BeanRows,
    Self::Cresset,
    Self::Quintain,
    Self::ArcheryButt,
    Self::Pell,
    Self::TroddenEarth {
      width: 10.0,
      depth: 8.0,
    },
  ];
}
