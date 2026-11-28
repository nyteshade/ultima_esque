//! The plain name of each yard thing.

use super::super::hedge_growth::HedgeGrowth;
use super::super::hedgerow::hedgerow_name;
use super::yard_item::YardItem;

impl YardItem {
  /// A plain name for the thing, for lists and file names.
  #[must_use]
  pub fn name(&self) -> &'static str {
    match self {
      Self::Well => "well",
      Self::Fountain => "fountain",
      Self::Stall { .. } => "stall",
      Self::Cart => "cart",
      Self::Lamp => "lamp",
      Self::Fence { .. } => "fence",
      Self::Hedge {
        growth: HedgeGrowth::Clipped,
        ..
      } => "hedge",
      Self::Hedge {
        growth: HedgeGrowth::Grown { stretch, height },
        ..
      } => hedgerow_name(*stretch, *height),
      Self::Paving { .. } => "paving",
      Self::Plot { .. } => "plot",
      Self::Washing { .. } => "washing",
      Self::Woodpile => "woodpile",
      Self::Seat { .. } => "seat",
      Self::Statue => "statue",
      Self::Trough => "trough",
      Self::HorseTrough => "horse-trough",
      Self::MountingBlock => "mounting-block",
      Self::HitchingRail => "hitching-rail",
      Self::HandCart => "hand-cart",
      Self::Wheelbarrow => "wheelbarrow",
      Self::BoundaryWall { .. } => "boundary-wall",
      Self::Flagpole { .. } => "flagpole",
      Self::Pond { .. } => "pond",
      Self::CabbageBed => "cabbage-bed",
      Self::Hurdle { .. } => "hurdle",
      Self::Paling { .. } => "paling",
      Self::FieldGate => "field-gate",
      Self::ChoppingBlock => "chopping-block",
      Self::Sawhorse => "sawhorse",
      Self::Ladder { .. } => "ladder",
      Self::LychGate => "lych-gate",
      Self::Stocks => "stocks",
      Self::NoticeBoard => "notice-board",
      Self::HangingSign { .. } => "hanging-sign",
      Self::Barrels => "barrels",
      Self::Crates => "crates",
      Self::Sacks => "sacks",
      Self::StoneShot => "stone-shot",
      Self::HayRick => "hay-rick",
      Self::HayRack => "hay-rack",
      Self::DungHeap => "dung-heap",
      Self::MarketCross => "market-cross",
      Self::Pump => "pump",
      Self::Cistern => "cistern",
      Self::Kennel { .. } => "kennel",
      Self::WallStair { .. } => "wall-stair",
      Self::Beehive => "beehive",
      Self::HenCoop => "hen-coop",
      Self::PigSty => "pig-sty",
      Self::Dovecote => "dovecote",
      Self::Grindstone => "grindstone",
      Self::TreeGuard => "tree-guard",
      Self::TreeBench => "tree-bench",
      Self::LeekBed => "leek-bed",
      Self::BeanRows => "bean-rows",
      Self::Cresset => "cresset",
      Self::Quintain => "quintain",
      Self::ArcheryButt => "archery-butt",
      Self::Pell => "pell",
      Self::TroddenEarth { .. } => "trodden-earth",
    }
  }
}
