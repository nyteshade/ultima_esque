//! A harbour: a pier, a boat and sheds.

use std::f64::consts::PI;

use rules::harbour_site::PIER_LENGTH;

use crate::building::{BuildingKind, BuildingStyle};
use crate::landmark::Monument;

use super::site::{Site, SitePart, SiteThing};
use super::site_builder::SiteBuilder;
use super::site_kind::SiteKind;

/// Size of a harbour, in metres: the pier's length out to sea and as much again of
/// shore behind it, 24 m wide. Three tiles by four.
const SIZE: (f64, f64) = (24.0, 2.0 * PIER_LENGTH + 8.0);

/// How far to the side of the pier the boat is moored, in metres. Same value as in
/// `renderer/models/harbour.js`.
const BOAT_ASIDE: f64 = 2.3;

/// How far short of the pier's end the boat lies, in metres. Same value as in
/// harbour.js.
const BOAT_FROM_END: f64 = 4.0;

/// Where the two sheds stand at the head of the pier, as (x, z) in metres from where
/// the pier leaves the shore.
const SHEDS: [(f64, f64); 2] = [(-6.0, -6.0), (6.5, -7.0)];

impl Site {
  /// A harbour: the pier running out to sea along +z from the origin, a rowing boat
  /// moored beside it, and two boarded sheds on the shore at its head, their doors to
  /// the water. The origin is where the pier leaves the shore, at the water's height.
  #[must_use]
  pub fn harbour(seed: u32) -> Self {
    let mut builder = SiteBuilder::new(SiteKind::Harbour, SIZE.0, SIZE.1, seed);

    for (x, z) in SHEDS {
      builder.building(BuildingKind::Shed, &BuildingStyle::BOARDED, x, z, 0.0);
    }

    let mut site = builder.finish();

    site.parts.push(SitePart {
      thing: SiteThing::Monument(Monument::Pier),
      x: 0.0,
      z: 0.0,
      turn: 0.0,
    });
    site.parts.push(SitePart {
      thing: SiteThing::Monument(Monument::RowingBoat),
      x: BOAT_ASIDE,
      z: PIER_LENGTH - BOAT_FROM_END,
      turn: PI,
    });
    site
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
