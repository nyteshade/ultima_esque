//! Each piece of furniture as a model.

use crate::detail::{Detail, Modelled};
use crate::model::{Collider, Model};

use super::extent::Standing;
use super::kit::Kit;
use super::piece::Piece;
use super::{chapel, craft, hall, home, kitchen, smithy, stable, store, tavern};

impl Piece {
  /// The outline that blocks a walker, for a piece that stands on the floor: its extent
  /// as a rectangle about the origin. `None` for a rug, a sconce or a candle.
  #[must_use]
  pub fn collider(&self) -> Option<Collider> {
    let extent = self.extent();

    (extent.standing == Standing::Floor).then(|| {
      Collider::rect(
        0.0,
        0.0,
        extent.half_width,
        extent.half_depth,
        extent.height,
      )
    })
  }
}

impl Modelled for Piece {
  fn model(&self, detail: Detail) -> Model {
    let mut kit = Kit::new(detail);
    let kit_ref = &mut kit;

    match *self {
      Self::Hearth { width, height } => home::hearth(kit_ref, self, width, height),
      Self::Table { width, depth } => home::table(kit_ref, width, depth),
      Self::Bench { width } => home::bench(kit_ref, self, width),
      Self::Stool => home::stool(kit_ref, self),
      Self::Bed { blanket } => home::bed(kit_ref, self, blanket),
      Self::Barrel => home::barrel(kit_ref, self),
      Self::Crate { side } => home::crate_box(kit_ref, self, side),
      Self::Counter { width } => home::counter(kit_ref, self, width),
      Self::Shelves => home::shelves(kit_ref, self),
      Self::Rug {
        width,
        depth,
        color,
      } => home::rug(kit_ref, self, width, depth, color),
      Self::Candle => home::candle(kit_ref, self),
      Self::Tableware => home::tableware(kit_ref, self),
      Self::Chest => home::chest(kit_ref, self),
      Self::Sack => home::sack(kit_ref, self),
      Self::Trough => home::trough(kit_ref, self),
      Self::HayPile => home::hay_pile(kit_ref, self),
      Self::Throne { color } => hall::throne(kit_ref, color),
      Self::Pillar { height, radius } => hall::pillar(kit_ref, height, radius),
      Self::Altar => hall::altar(kit_ref),
      Self::Rack => hall::rack(kit_ref),
      Self::Brazier => hall::brazier(kit_ref),
      Self::Sconce { lit } => hall::sconce(kit_ref, self, lit),
      Self::Banner { color } => hall::banner(kit_ref, self, color),
      Self::Tomb => hall::tomb(kit_ref),
      Self::Bones => hall::bones(kit_ref, self),
      Self::Boulder => hall::boulder(kit_ref, self),
      Self::Stalagmite => hall::stalagmite(kit_ref),
      Self::Mushrooms => hall::mushrooms(kit_ref, self),
      Self::Millstones => hall::millstones(kit_ref),
      Self::Lantern => hall::lantern(kit_ref, self),
      Self::BarCounter { width } => tavern::bar_counter(kit_ref, self, width),
      Self::CaskStillage => tavern::cask_stillage(kit_ref, self),
      Self::Settle { width } => tavern::settle(kit_ref, self, width),
      Self::Chair => home::chair(kit_ref, self),
      Self::Cupboard => home::cupboard(kit_ref, self),
      Self::Bucket => home::bucket(kit_ref, self),
      Self::Ladder { height } => home::ladder(kit_ref, self, height),
      Self::Pallet { blanket } => home::pallet(kit_ref, self, blanket),
      Self::Dresser => home::dresser(kit_ref, self),
      Self::DoubleBed { blanket } => home::double_bed(kit_ref, self, blanket),
      Self::BunkBed { blanket } => home::bunk_bed(kit_ref, self, blanket),
      Self::BoxBed { blanket, curtain } => home::box_bed(kit_ref, self, blanket, curtain),
      Self::Cradle { blanket } => home::cradle(kit_ref, self, blanket),
      Self::Washstand => home::washstand(kit_ref, self),
      Self::WritingDesk => home::writing_desk(kit_ref, self),
      Self::LongTable { length } => home::long_table(kit_ref, length),
      Self::HighTable { width } => hall::high_table(kit_ref, self, width),
      Self::Pew { width } => chapel::pew(kit_ref, self, width),
      Self::Lectern => chapel::lectern(kit_ref, self),
      Self::Font => chapel::font(kit_ref, self),
      Self::CandleStand => hall::candle_stand(kit_ref, self),
      Self::Chandelier { chain } => hall::chandelier(kit_ref, chain),
      Self::CoatPegs { width, cloak } => hall::coat_pegs(kit_ref, self, width, cloak),
      Self::WorkTable => kitchen::work_table(kit_ref),
      Self::SpinningWheel => craft::spinning_wheel(kit_ref, self),
      Self::Loom { weave } => craft::loom(kit_ref, self, weave),
      Self::WashTub => kitchen::wash_tub(kit_ref, self),
      Self::FireTools => kitchen::fire_tools(kit_ref, self),
      Self::ButterChurn => kitchen::butter_churn(kit_ref, self),
      Self::Firewood => kitchen::firewood(kit_ref),
      Self::StallPartition { length } => stable::stall_partition(kit_ref, length),
      Self::HayRack => stable::hay_rack(kit_ref, self),
      Self::TackPegs => stable::tack_pegs(kit_ref),
      Self::Anvil => smithy::anvil(kit_ref),
      Self::Forge { height } => smithy::forge(kit_ref, self, height),
      Self::Bellows => smithy::bellows(kit_ref),
      Self::QuenchTrough => smithy::quench_trough(kit_ref),
      Self::ToolRack => smithy::tool_rack(kit_ref),
      Self::CookingHearth { width, height } => {
        kitchen::cooking_hearth(kit_ref, self, width, height);
      }
      Self::RecordsChest => home::records_chest(kit_ref),
      Self::SackStack => store::sack_stack(kit_ref, self),
      Self::GrainBin => store::grain_bin(kit_ref, self),
      Self::Windlass => store::windlass(kit_ref),
      Self::ArmourStand => store::armour_stand(kit_ref),
      Self::Dais { width, depth } => hall::dais(kit_ref, width, depth),
      Self::Tapestry {
        width,
        drop,
        top,
        color,
        border,
      } => hall::tapestry(kit_ref, self, (width, drop), top, (color, border)),
    }

    kit.finish(self)
  }
}
