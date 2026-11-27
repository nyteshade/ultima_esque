//! A harbour: a pier, boats, sheds and a storehouse.

use std::f64::consts::PI;

use rules::harbour_site::PIER_LENGTH;

use crate::building::{BuildingKind, BuildingStyle};
use crate::landmark::Monument;
use crate::yard::YardItem;

use super::site::{Site, SiteThing};
use super::site_builder::SiteBuilder;
use super::site_kind::SiteKind;

/// Size of a harbour, in metres: the pier's length out to sea and as much again of
/// shore behind it, 24 m wide. Three tiles by four. The world is sited for a harbour
/// of this size (`metadata/site-footprints.json`), so what is added to one stands
/// between its sheds.
const SIZE: (f64, f64) = (24.0, 2.0 * PIER_LENGTH + 8.0);

/// How far to the side of the pier a boat is moored, in metres. Same value as in
/// `renderer/models/harbour.js`.
const BOAT_ASIDE: f64 = 2.3;

/// How far short of the pier's end the first boat lies, in metres. Same value as in
/// harbour.js. The second lies as far from the shore, on the pier's other side.
const BOAT_FROM_END: f64 = 4.0;

/// Where the two sheds stand at the head of the pier, as (x, z) in metres from where
/// the pier leaves the shore: net and sail lofts, their doors to the water.
const SHEDS: [(f64, f64); 2] = [(-6.0, -6.0), (6.5, -7.0)];

/// Where a hand cart waits by the pier's head, a lamp marks it, firewood is stacked
/// between the sheds and a bench looks out to sea, each as (x, z): all on the quay
/// between the two sheds and clear of the ground before their doors.
const QUAY_THINGS: [(f64, f64); 4] = [(2.6, -1.8), (-1.8, -0.8), (-0.6, -7.6), (6.5, -1.2)];

/// Where barrels, crates and sacks wait on the quay to be carried down the pier, each
/// as (x, z): beside the pier's head, clear of the way onto it.
const QUAY_GOODS: [(f64, f64); 3] = [(-3.2, -2.4), (3.4, -4.6), (-2.6, -4.4)];

impl Site {
  /// A harbour: the pier running out to sea along +z from the origin, a rowing boat
  /// moored each side of it, two boarded sheds on the shore at its head, their doors
  /// to the water, and on the quay between them a hand cart, a lamp, a bench
  /// and firewood. The origin is where the pier leaves the shore, at the water's
  /// height.
  #[must_use]
  pub fn harbour(seed: u32) -> Self {
    let mut builder = SiteBuilder::new(SiteKind::Harbour, SIZE.0, SIZE.1, seed);

    for (x, z) in SHEDS {
      builder.building(BuildingKind::Shed, &BuildingStyle::BOARDED, x, z, 0.0);
    }

    builder.fixed(SiteThing::Monument(Monument::Pier), 0.0, 0.0, 0.0);
    builder.fixed(
      SiteThing::Monument(Monument::RowingBoat),
      BOAT_ASIDE,
      PIER_LENGTH - BOAT_FROM_END,
      PI,
    );
    builder.fixed(
      SiteThing::Monument(Monument::RowingBoat),
      -BOAT_ASIDE,
      BOAT_FROM_END,
      0.0,
    );

    let cart_turn = builder.wander(1.0);
    let [cart, lamp, wood, seat] = QUAY_THINGS;

    builder.yard(YardItem::HandCart, cart.0, cart.1, cart_turn);
    builder.yard(YardItem::Lamp, lamp.0, lamp.1, 0.0);
    builder.yard(YardItem::Woodpile, wood.0, wood.1, 0.0);
    builder.yard(YardItem::Seat { backed: true }, seat.0, seat.1, 0.0);

    for (goods, (x, z)) in [YardItem::Barrels, YardItem::Crates, YardItem::Sacks]
      .into_iter()
      .zip(QUAY_GOODS)
    {
      builder.yard(goods, x, z, 0.0);
    }

    builder.finish()
  }

  /// The layout of a kind of settlement, varied by `seed`, in temperate country.
  #[must_use]
  pub fn of(kind: SiteKind, seed: u32) -> Self {
    let climate = rules::interiors::climate::Climate::Temperate;

    match kind {
      SiteKind::Village => Self::village(seed, climate),
      SiteKind::Town => Self::town(seed, climate),
      SiteKind::Keep => Self::keep(seed),
      SiteKind::Citadel => Self::citadel(seed),
      SiteKind::Harbour => Self::harbour(seed),
    }
  }
}
