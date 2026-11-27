//! Every model there is, gathered from each area under one name each.

use crate::building::{BuildingKind, BuildingPlan};
use crate::detail::{Detail, LodChain, LodLadder, Modelled};
use crate::dungeon::{DungeonKind, DungeonLevel};
use crate::furniture::Piece;
use crate::landmark::Monument;
use crate::model::Model;
use crate::prop::{Prop, PropSpecies};
use crate::site::{Site, SiteKind};
use crate::yard::YardItem;

use super::catalog_entry::CatalogEntry;

/// The seed of the buildings, settlements and dungeons shown in the catalog. Any fixed
/// number serves; 1 is the browser version's default seed for a room.
const CATALOG_SEED: u32 = 1;

/// One thing in the catalog, before it is drawn up: plans and layouts are only made for
/// the things that are asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Subject {
  /// A prop model, as its first individual; the others differ in shape, not in cost.
  Prop(PropSpecies),
  /// A piece of furniture at its usual size.
  Piece(Piece),
  /// A landmark that is not a building.
  Monument(Monument),
  /// Something that stands in a yard.
  Yard(YardItem),
  /// A kind of building, furnished, in its usual style.
  Building(BuildingKind),
  /// The first level of a kind of dungeon.
  Dungeon(DungeonKind),
  /// A kind of settlement.
  Site(SiteKind),
}

impl Subject {
  /// Every model there is.
  fn all() -> Vec<Self> {
    let mut all: Vec<Self> = PropSpecies::ALL.into_iter().map(Self::Prop).collect();

    all.extend(Piece::SAMPLES.into_iter().map(Self::Piece));
    all.extend(Monument::ALL.into_iter().map(Self::Monument));
    all.extend(YardItem::SAMPLES.into_iter().map(Self::Yard));
    all.extend(BuildingKind::ALL.into_iter().map(Self::Building));
    all.extend(DungeonKind::ALL.into_iter().map(Self::Dungeon));
    all.extend(SiteKind::ALL.into_iter().map(Self::Site));
    all
  }

  /// The subject's catalog name: its area, a slash and its own name.
  fn name(&self) -> String {
    match self {
      Self::Prop(species) => format!("prop/{}", species.model_id()),
      Self::Piece(piece) => format!("furniture/{}", piece.name()),
      Self::Monument(monument) => format!("landmark/{}", monument.name()),
      Self::Yard(item) => format!("yard/{}", item.name()),
      Self::Building(kind) => format!("building/{}", kind.name()),
      Self::Dungeon(kind) => format!("dungeon/{}", kind.name()),
      Self::Site(kind) => format!("site/{}", kind.name()),
    }
  }

  /// The subject drawn up, ready to be built at any level of detail.
  fn drawn_up(&self) -> Box<dyn Modelled> {
    match *self {
      Self::Prop(species) => Box::new(Prop {
        species,
        variant: 0,
      }),
      Self::Piece(piece) => Box::new(piece),
      Self::Monument(monument) => Box::new(monument),
      Self::Yard(item) => Box::new(item),
      Self::Building(kind) => Box::new(BuildingPlan::of(
        kind,
        CATALOG_SEED,
        &BuildingPlan::usual_style(kind),
      )),
      Self::Dungeon(kind) => Box::new(DungeonLevel::new(kind, CATALOG_SEED, 1)),
      Self::Site(kind) => Box::new(Site::of(kind, CATALOG_SEED)),
    }
  }

  /// The subject with a catalog name.
  fn named(name: &str) -> Option<Self> {
    Self::all()
      .into_iter()
      .find(|subject| subject.name() == name)
  }
}

/// The name of every model in the catalog.
#[must_use]
pub fn model_names() -> Vec<String> {
  Subject::all().iter().map(Subject::name).collect()
}

/// The model with a catalog name, built at one level of detail, or `None` if there is no
/// model of that name.
#[must_use]
pub fn named_model(name: &str, detail: Detail) -> Option<Model> {
  Subject::named(name).map(|subject| subject.drawn_up().model(detail))
}

/// The model with a catalog name at all four levels of detail, at `quality` (1 is the
/// stock budget), or `None` if there is no model of that name.
#[must_use]
pub fn named_lods(name: &str, quality: f64) -> Option<LodChain> {
  Subject::named(name).map(|subject| subject.drawn_up().lods(quality))
}

/// The model with a catalog name at seven steps of detail, each twice as coarse as the
/// one before, at `quality` (1 is the stock budget), or `None` if there is no model of
/// that name.
#[must_use]
pub fn named_ladder(name: &str, quality: f64) -> Option<LodLadder> {
  Subject::named(name).map(|subject| subject.drawn_up().ladder(quality))
}

/// Every model with its triangle count at each level of detail and its size, built at
/// `quality` (1 is the stock budget). This is the list to read when deciding where more
/// detail can be afforded.
#[must_use]
pub fn catalog(quality: f64) -> Vec<CatalogEntry> {
  Subject::all()
    .into_iter()
    .map(|subject| {
      let chain = subject.drawn_up().lods(quality);
      let size = chain.levels[0]
        .bounds()
        .map_or([0.0; 3], |bounds| bounds.size());

      CatalogEntry {
        name: subject.name(),
        triangles: chain.triangle_counts(),
        rungs: chain.rung_triangle_counts(),
        size,
      }
    })
    .collect()
}
