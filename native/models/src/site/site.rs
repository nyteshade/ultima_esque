//! A settlement: what stands in it and where.

use crate::building::BuildingPlan;
use crate::detail::{Detail, Modelled};
use crate::landmark::Monument;
use crate::math::Vec3;
use crate::model::Model;
use crate::prop::Prop;
use crate::yard::YardItem;

use super::curtain_wall::CurtainWall;
use super::site_kind::SiteKind;

/// Side of a map tile, in metres. Same value as `tileSizeMeters` in the world file's
/// manifest.
pub(super) const TILE: f64 = 10.0;

/// One thing that stands in a settlement.
#[derive(Debug, Clone, PartialEq)]
pub enum SiteThing {
  /// A building, with its plan.
  Building(Box<BuildingPlan>),
  /// Something that stands in a yard.
  Yard(YardItem),
  /// A tree or another prop.
  Prop(Prop),
  /// A landmark that is not a building.
  Monument(Monument),
  /// The wall round the place.
  Wall(CurtainWall),
}

/// One thing in a settlement and where it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct SitePart {
  /// The thing.
  pub thing: SiteThing,
  /// Its middle: metres east of the settlement's middle.
  pub x: f64,
  /// Its middle: metres south of the settlement's middle.
  pub z: f64,
  /// How it is turned about the vertical, in radians (a quarter turn carries a front
  /// that faces south to face east).
  pub turn: f64,
}

/// A settlement laid out at true scale: its extent and everything in it. Its middle is
/// the origin and its gate is in the south side.
#[derive(Debug, Clone, PartialEq)]
pub struct Site {
  /// What it is.
  pub kind: SiteKind,
  /// Its size along x, in metres, over its wall.
  pub width: f64,
  /// Its size along z, in metres.
  pub depth: f64,
  /// Everything in it.
  pub parts: Vec<SitePart>,
}

impl SiteThing {
  /// The thing as a model.
  pub(super) fn model(&self, detail: Detail) -> Model {
    match self {
      Self::Building(plan) => plan.model(detail),
      Self::Yard(item) => item.model(detail),
      Self::Prop(prop) => prop.model(detail),
      Self::Monument(monument) => monument.model(detail),
      Self::Wall(wall) => wall.model(detail),
    }
  }
}

impl Site {
  /// How many map tiles the settlement covers, across and down: its extent over the
  /// 10 m tile, rounded up. The world file gives a settlement one tile; this is what a
  /// true-scale one needs levelled.
  #[must_use]
  pub fn tiles(&self) -> (usize, usize) {
    (
      crate::number::whole((self.width / TILE).ceil()),
      crate::number::whole((self.depth / TILE).ceil()),
    )
  }

  /// The buildings of the settlement, each with where it stands and how it is turned.
  pub fn buildings(&self) -> impl Iterator<Item = (&BuildingPlan, &SitePart)> + '_ {
    self.parts.iter().filter_map(|part| match &part.thing {
      SiteThing::Building(plan) => Some((plan.as_ref(), part)),
      _ => None,
    })
  }
}

impl Modelled for Site {
  /// The whole settlement as one model, each thing built at `detail` and stood in its
  /// place, with every collision outline and marker carried along. A renderer that
  /// wants each building at its own level of detail builds the parts one by one
  /// instead.
  fn model(&self, detail: Detail) -> Model {
    let mut model = Model::new();

    for part in &self.parts {
      model.add_placed(
        &part.thing.model(detail),
        part.turn,
        Vec3::new(part.x, 0.0, part.z),
      );
    }

    model
  }
}
