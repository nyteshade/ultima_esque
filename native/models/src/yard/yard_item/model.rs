//! Which builder makes each yard thing.

use crate::detail::{Detail, Lod, Modelled};
use crate::landmark::kit::{built_alike, finer_rung};
use crate::model::Model;

use super::super::hedge_growth::HedgeGrowth;
use super::super::{
  archery_butt, barrels, bean_rows, beehive, boundary_wall, cabbage_bed, cart, chopping_block,
  cistern, crates, cresset, dovecote, dung_heap, fence, field_gate, flagpole, fountain, grindstone,
  hand_cart, hanging_sign, hay_rack, hay_rick, hedge, hedgerow, hedgerow_standin, hen_coop,
  hitching_rail, horse_trough, hurdle, kennel, ladder, lamp, leek_bed, lych_gate, market_cross,
  mounting_block, notice_board, paling, paving, pell, pig_sty, plot, pond, pump, quintain, sacks,
  sawhorse, seat, stall, statue, stocks, stone_shot, tree_bench, tree_guard, trodden_earth, trough,
  wall_stair, washing, well, wheelbarrow, woodpile,
};
use super::yard_item::YardItem;

impl Modelled for YardItem {
  fn model(&self, detail: Detail) -> Model {
    match self {
      // A hedge's far stand-in is a few large billows where the finer level has many
      // small ones, so its faces are turned more squarely to the sky than the crowd
      // they stand for. It is painted corner by corner from the rung before it, as the
      // broadleaf's horizon stand-in is, so that it is lit as the hedge it replaces.
      Self::Hedge {
        growth: HedgeGrowth::Grown { .. },
        ..
      } => {
        let mut model = self.built(detail);

        if matches!(detail.lod, Lod::Near | Lod::Middle) {
          return model;
        }

        let finer = self.built(finer_rung(detail));

        hedgerow_standin::painted_like_leaves(&mut model, &finer);

        model
      }
      _ => built_alike(detail, |detail| self.built(detail)),
    }
  }
}

impl YardItem {
  /// The thing as its own builder makes it at `detail`, before a far level's stand-in
  /// is painted from the finer model.
  fn built(&self, detail: Detail) -> Model {
    match *self {
      Self::Well => well::build(detail),
      Self::Fountain => fountain::build(detail),
      Self::Stall { awning } => stall::build(awning, detail),
      Self::Cart => cart::build(detail),
      Self::Lamp => lamp::build(detail),
      Self::Fence { length } => fence::build(length, detail),
      Self::Hedge {
        width,
        depth,
        growth: HedgeGrowth::Clipped,
      } => hedge::build(width, depth, detail),
      Self::Hedge {
        width,
        depth,
        growth: HedgeGrowth::Grown { stretch, height },
      } => hedgerow::build(width, depth, stretch, height, detail),
      Self::Paving {
        width,
        depth,
        color,
      } => paving::build(width, depth, color, detail),
      Self::Plot { width, depth } => plot::build(width, depth, detail),
      Self::Washing { length } => washing::build(length, detail),
      Self::Woodpile => woodpile::build(detail),
      Self::Seat { backed } => seat::build(backed, detail),
      Self::Statue => statue::build(detail),
      Self::Trough => trough::build(detail),
      Self::HorseTrough => horse_trough::build(detail),
      Self::MountingBlock => mounting_block::build(detail),
      Self::HitchingRail => hitching_rail::build(detail),
      Self::HandCart => hand_cart::build(detail),
      Self::Wheelbarrow => wheelbarrow::build(detail),
      Self::BoundaryWall { length } => boundary_wall::build(length, detail),
      Self::Flagpole { banner } => flagpole::build(banner, detail),
      Self::Pond { width, depth } => pond::build(width, depth, detail),
      Self::CabbageBed => cabbage_bed::build(detail),
      Self::Hurdle { length } => hurdle::build(length, detail),
      Self::Paling { length } => paling::build(length, detail),
      Self::FieldGate => field_gate::build(detail),
      Self::ChoppingBlock => chopping_block::build(detail),
      Self::Sawhorse => sawhorse::build(detail),
      Self::Ladder { height } => ladder::build(height, detail),
      Self::LychGate => lych_gate::build(detail),
      Self::Stocks => stocks::build(detail),
      Self::NoticeBoard => notice_board::build(detail),
      Self::HangingSign { board, emblem } => hanging_sign::build(board, emblem, detail),
      Self::Barrels => barrels::build(detail),
      Self::Crates => crates::build(detail),
      Self::Sacks => sacks::build(detail),
      Self::StoneShot => stone_shot::build(detail),
      Self::HayRick => hay_rick::build(detail),
      Self::HayRack => hay_rack::build(detail),
      Self::DungHeap => dung_heap::build(detail),
      Self::MarketCross => market_cross::build(detail),
      Self::Pump => pump::build(detail),
      Self::Cistern => cistern::build(detail),
      Self::Kennel { length } => kennel::build(length, detail),
      Self::WallStair { height, width } => wall_stair::build(height, width, detail),
      Self::Beehive => beehive::build(detail),
      Self::HenCoop => hen_coop::build(detail),
      Self::PigSty => pig_sty::build(detail),
      Self::Dovecote => dovecote::build(detail),
      Self::Grindstone => grindstone::build(detail),
      Self::TreeGuard => tree_guard::build(detail),
      Self::TreeBench => tree_bench::build(detail),
      Self::LeekBed => leek_bed::build(detail),
      Self::BeanRows => bean_rows::build(detail),
      Self::Cresset => cresset::build(detail),
      Self::Quintain => quintain::build(detail),
      Self::ArcheryButt => archery_butt::build(detail),
      Self::Pell => pell::build(detail),
      Self::TroddenEarth { width, depth } => trodden_earth::build(width, depth, detail),
    }
  }
}
