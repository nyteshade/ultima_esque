//! One thing in a place's plan.

use super::collider::Collider;
use super::door::Door;
use super::item_light::ItemLight;
use super::made::Made;
use super::patch::Patch;
use super::person::Person;
use super::point::Point;

/// One thing in a place's plan: which builder made it and with what, and the plain facts
/// about it that the place goes by. Mirrors the `Item` typedef in
/// `renderer/interiors/furniture/common.js` without its painted parts.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
  /// What it is and what it was made with: the plan data a model is built from.
  pub made: Made,
  /// Floor area the avatar can't walk through.
  pub collider: Option<Collider>,
  /// A point light it gives off.
  pub light: Option<ItemLight>,
  /// Where its lamp hangs, for things that light the street at night.
  pub lamp: Option<Point>,
  /// Ground it covers, where nothing grows.
  pub paved: Option<Patch>,
  /// Where smoke leaves it, for things with a chimney.
  pub smoke: Option<Point>,
  /// A door on it that leads somewhere.
  pub door: Option<Door>,
  /// Someone who stands here.
  pub person: Option<Person>,
}

impl Item {
  /// A thing that blocks nothing, lights nothing and leads nowhere.
  pub(crate) fn bare(made: Made) -> Self {
    Self {
      made,
      collider: None,
      light: None,
      lamp: None,
      paved: None,
      smoke: None,
      door: None,
      person: None,
    }
  }
}
