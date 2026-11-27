//! What one thing that stands on the land is: the model it is drawn from.

use std::sync::Arc;

use models::{
  BuildingPlan, Collider, Detail, Footprint, Lod, LodChain, Modelled, Monument, Prop, YardItem,
};
use render::ModelId;

use super::built::{BridgeDeck, DoorSteps, Plinth, WallStretch};
use super::making::Making;
use super::model_book::ModelBook;

/// Half the side of the ground a tree is taken to stand on, in metres: its trunk and the
/// roots round it. Same value as `TRUNK_GROUND` in `models/src/site/site_builder.rs`.
const TRUNK_GROUND: f64 = 0.6;

/// What stands somewhere: which model it is drawn from.
#[derive(Debug, Clone, PartialEq)]
pub enum Subject {
  /// A building, built inside and out from its plan.
  Building {
    /// The plan.
    plan: Arc<BuildingPlan>,
    /// The name its model is kept under: each building is an individual, so the name
    /// says which landmark it belongs to and which of that landmark's things it is.
    name: String,
  },
  /// Something that stands in a yard or a street.
  Yard(YardItem),
  /// A tree or another prop.
  Prop(Prop),
  /// A landmark that is not a building.
  Monument(Monument),
  /// A stretch of a settlement's wall.
  Wall(WallStretch),
  /// The stone base under a building on a slope.
  Plinth(Plinth),
  /// The steps from a door down to lower ground.
  Steps(DoorSteps),
  /// A bridge's deck.
  Bridge(BridgeDeck),
}

impl Subject {
  /// The thing as something that can be built at any level of detail.
  fn modelled(&self) -> &dyn Modelled {
    match self {
      Self::Building { plan, .. } => plan.as_ref(),
      Self::Yard(item) => item,
      Self::Prop(prop) => prop,
      Self::Monument(monument) => monument,
      Self::Wall(wall) => wall,
      Self::Plinth(plinth) => plinth,
      Self::Steps(steps) => steps,
      Self::Bridge(deck) => deck,
    }
  }

  /// The name the thing's model is kept under in the book: two things with the same name
  /// are drawn from one model. Everything but a building is named by its own measures.
  #[must_use]
  pub fn name(&self) -> String {
    match self {
      Self::Building { name, .. } => name.clone(),
      other => format!("{other:?}"),
    }
  }

  /// The number and the model the thing is drawn from, built if this is the first time
  /// it is asked for. `None` for a prop of a species the book does not have.
  #[must_use]
  pub fn chain(&self, book: &ModelBook) -> Option<(ModelId, Arc<LodChain>)> {
    self.chain_by(book, Making::Build)
  }

  /// As [`Subject::chain`], building the model only if `making` lets it: with
  /// [`Making::OnlyBuilt`], `None` for a model not built yet as well.
  #[must_use]
  pub fn chain_by(&self, book: &ModelBook, making: Making) -> Option<(ModelId, Arc<LodChain>)> {
    match (self, making) {
      (Self::Prop(prop), _) => book.prop(*prop, making),
      (other, Making::Build) => {
        Some(book.extra(&other.name(), |quality| other.modelled().lods(quality)))
      }
      (other, Making::OnlyBuilt) => book.extra_built(&other.name()),
    }
  }

  /// Builds the model of every part of this thing that turns (a door leaf, a mill's
  /// sails, a lighthouse's lamp), each under the name [`Mover::of_site`] asks for it by.
  /// Called on the chunk builder's thread, so that a frame finds them built: building one
  /// on the frame's own thread is what made a frame in a town take 50 ms.
  ///
  /// [`Mover::of_site`]: super::Mover::of_site
  pub fn build_parts(&self, book: &ModelBook) {
    let Self::Building { .. } = self else {
      return;
    };
    let Some((_, whole)) = self.chain(book) else {
      return;
    };

    for (part, moving) in whole.levels[0].moving.iter().enumerate() {
      let name = format!("{}#{part}", self.name());

      let _ = book.extra(&name, |_| super::mover::part_alone(&whole, moving));
    }
  }

  /// True for a thing that lies flat on the ground and so casts no shadow worth
  /// drawing: paving, and a vegetable plot's rows.
  #[must_use]
  pub fn lies_flat(&self) -> bool {
    matches!(
      self,
      Self::Yard(YardItem::Paving { .. } | YardItem::Plot { .. })
    )
  }

  /// The ground the thing covers where it stands at the origin unturned: a building's
  /// outline over its walls, a tree's trunk, and for anything else the box its model
  /// fits in, seen from above. `None` for a thing with nothing in it.
  #[must_use]
  pub fn outline(&self) -> Option<Collider> {
    match self {
      Self::Building { plan, .. } => Some(match plan.footprint {
        Footprint::Rect { width, depth } => {
          Collider::rect(0.0, 0.0, width / 2.0, depth / 2.0, plan.eaves())
        }
        Footprint::Round { radius, .. } => Collider::round(0.0, 0.0, radius, plan.eaves()),
      }),
      Self::Prop(_) => Some(Collider::round(0.0, 0.0, TRUNK_GROUND, TRUNK_GROUND)),
      other => {
        // The coarsest level is the cheapest to build and covers the same ground.
        let bounds = other
          .modelled()
          .model(Detail::stock(Lod::Horizon))
          .bounds()?;

        Some(Collider::rect(
          (bounds.min[0] + bounds.max[0]) / 2.0,
          (bounds.min[2] + bounds.max[2]) / 2.0,
          (bounds.max[0] - bounds.min[0]) / 2.0,
          (bounds.max[2] - bounds.min[2]) / 2.0,
          bounds.max[1],
        ))
      }
    }
  }
}
