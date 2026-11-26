//! Each piece of furniture as a model.

use crate::detail::{Detail, Modelled};
use crate::model::{Collider, Model};

use super::extent::Standing;
use super::kit::Kit;
use super::piece::Piece;
use super::{hall, home};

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
      Self::Table { width, depth } => home::table(kit_ref, self, width, depth),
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
      Self::Tomb => hall::tomb(kit_ref, self),
      Self::Bones => hall::bones(kit_ref, self),
      Self::Boulder => hall::boulder(kit_ref, self),
      Self::Stalagmite => hall::stalagmite(kit_ref),
      Self::Mushrooms => hall::mushrooms(kit_ref, self),
      Self::Millstones => hall::millstones(kit_ref),
      Self::Lantern => hall::lantern(kit_ref, self),
    }

    kit.finish(self)
  }
}
