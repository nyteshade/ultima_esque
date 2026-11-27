//! Prints a settlement's layout as text: one line for each thing with the ground it
//! covers, to read a plan (or draw it) without building a single mesh of a house.
//!
//! ```text
//! cargo run -p models --example site_plan -- KIND [SEED] [CLIMATE]
//! ```
//!
//! `KIND` is `town`, `village`, `keep`, `citadel` or `harbour`; `SEED` a number (1 if
//! left out); `CLIMATE` one of `temperate`, `arid`, `boreal`, `cold`, `tropic`
//! (temperate if left out; only a town and a village are built by climate).
//!
//! Each line is `class name west east north south turn`, in metres east and south of
//! the settlement's middle and degrees: `class` is `building`, `yard`, `prop`,
//! `monument` or `wall`. A building's ground is its outline over its walls; anything
//! else's is the box its model fits in. The first line is the settlement's own extent,
//! the last its measures.

use std::error::Error;
use std::io::Write as _;

use models::{Collider, Detail, Lod, Modelled, Site, SiteKind, SiteThing, Vec3};
use rules::interiors::climate::Climate;

/// The climates by the names they are asked for by.
const CLIMATES: [Climate; 5] = [
  Climate::Temperate,
  Climate::Arid,
  Climate::Boreal,
  Climate::Cold,
  Climate::Tropic,
];

/// The ground a part covers, as (west, east, north, south), and its class and name.
fn ground(
  thing: &SiteThing,
  x: f64,
  z: f64,
  turn: f64,
) -> Option<(&'static str, String, [f64; 4])> {
  let boxed = |model: &models::Model| {
    let bounds = model.bounds()?;

    Some(Collider::rect(
      f64::midpoint(bounds.min[0], bounds.max[0]),
      f64::midpoint(bounds.min[2], bounds.max[2]),
      (bounds.max[0] - bounds.min[0]) / 2.0,
      (bounds.max[2] - bounds.min[2]) / 2.0,
      0.0,
    ))
  };
  let horizon = Detail::stock(Lod::Horizon);
  let (class, name, outline) = match thing {
    SiteThing::Building(plan) => {
      let (half_x, half_z) = plan.footprint.half_extent();

      (
        "building",
        plan.kind.name().to_owned(),
        Collider::rect(0.0, 0.0, half_x, half_z, 0.0),
      )
    }
    SiteThing::Yard(item) => ("yard", item.name().to_owned(), boxed(&item.model(horizon))?),
    SiteThing::Prop(prop) => (
      "prop",
      prop.species.model_id().to_owned(),
      Collider::rect(0.0, 0.0, 0.6, 0.6, 0.0),
    ),
    SiteThing::Monument(monument) => (
      "monument",
      monument.name().to_owned(),
      boxed(&monument.model(horizon))?,
    ),
    SiteThing::Wall(wall) => (
      "wall",
      "wall".to_owned(),
      Collider::rect(0.0, 0.0, wall.half_width, wall.half_depth, 0.0),
    ),
  };
  let placed = outline.placed(turn, Vec3::new(x, 0.0, z));
  let (half_x, half_z) = placed.half_extent();

  Some((
    class,
    name,
    [
      placed.x - half_x,
      placed.x + half_x,
      placed.z - half_z,
      placed.z + half_z,
    ],
  ))
}

fn main() -> Result<(), Box<dyn Error>> {
  let arguments: Vec<String> = std::env::args().skip(1).collect();
  let kind = arguments.first().map_or("town", String::as_str);
  let seed: u32 = arguments.get(1).map_or(Ok(1), |text| text.parse())?;
  let climate = arguments
    .get(2)
    .and_then(|name| CLIMATES.into_iter().find(|climate| climate.id() == name))
    .unwrap_or(Climate::Temperate);
  let site = match kind {
    "village" => Site::village(seed, climate),
    "keep" => Site::keep(seed),
    "citadel" => Site::citadel(seed),
    "harbour" => Site::harbour(seed),
    _ => Site::town(seed, climate),
  };
  let mut out = std::io::stdout().lock();

  writeln!(
    out,
    "site {} {:.2} {:.2} {:.2} {:.2} 0",
    SiteKind::name(site.kind),
    -site.width / 2.0,
    site.width / 2.0,
    -site.depth / 2.0,
    site.depth / 2.0
  )?;

  for part in &site.parts {
    if let Some((class, name, [west, east, north, south])) =
      ground(&part.thing, part.x, part.z, part.turn)
    {
      writeln!(
        out,
        "{class} {name} {west:.2} {east:.2} {north:.2} {south:.2} {:.0}",
        part.turn.to_degrees()
      )?;
    }
  }

  writeln!(
    out,
    "measures buildings {} dwellings {} roofed {:.0} m2 of {:.0} m2 ({:.1}%)",
    site.buildings().count(),
    site.dwellings(),
    site.roofed_area(),
    site.enclosed_area(),
    site.roofed_share() * 100.0
  )?;
  Ok(())
}
