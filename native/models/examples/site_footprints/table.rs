//! The table of site footprints: the ground each thing that the world must make room for
//! covers, measured from the models themselves. `tools/worldgen` reads the table to
//! choose sites and `tools/precompute` reads it to level them, so neither holds a size of
//! its own. `main.rs` writes the table; `tests/site_footprints.rs` holds the written one
//! to what this builds, so a layout that grows fails a test until the table is written
//! again and the world sited again.

use std::fmt::Write as _;

#[path = "gateway.rs"]
mod gateway;
#[path = "row.rs"]
mod row;

use models::{
  BuildingKind, BuildingPlan, BuildingStyle, Detail, Lod, Modelled, Monument, Site, SiteThing,
};
use rules::interiors::climate::Climate;

use gateway::gateway;
pub(crate) use row::{Row, Unmeasured};
use row::{rounded, written};

/// The seeds each layout is built with. A settlement's seed comes from its place on the
/// map, so any number may turn up: these are small ones, the world's own seed, and three
/// with high bits set. The table keeps the largest extent any of them gives.
const SEEDS: [u32; 8] = [
  1,
  7,
  42,
  1337,
  20_261_124,
  0x9e37_79b9,
  0xdead_beef,
  u32::MAX,
];

/// Every climate a town or a village is built for, which is each row's variant.
const CLIMATES: [Climate; 5] = [
  Climate::Temperate,
  Climate::Arid,
  Climate::Boreal,
  Climate::Cold,
  Climate::Tropic,
];

/// The variant of a layout that is the same in every climate.
const ANY: &str = "any";

/// The row of one settlement layout in one climate: the largest extent over the seeds,
/// and the wall and the gateway, which must be the same for every seed.
///
/// # Errors
///
/// [`Unmeasured`] if a layout has nothing in it, its gateway cannot be measured, or its
/// wall or gateway differs from one seed to the next (the table has one row for all).
fn site_row(
  model: &'static str,
  variant: &'static str,
  build: impl Fn(u32) -> Site,
) -> Result<Row, Unmeasured> {
  let mut row: Option<Row> = None;

  for seed in SEEDS {
    let site = build(seed);
    let built = site.model(Detail::stock(Lod::Near));
    let name = format!("{model} ({variant}, seed {seed})");
    let Some(bounds) = built.bounds() else {
      return Err(Unmeasured(format!("{name}: nothing stands in it")));
    };
    let wall = site.parts.iter().find_map(|part| match &part.thing {
      SiteThing::Wall(wall) => Some((rounded(wall.thickness), rounded(wall.height))),
      _ => None,
    });
    let gate = gateway(&name, &site, &built.colliders)?
      .map(|(middle, width)| (rounded(middle), rounded(width)));
    let plan = Some((rounded(site.width), rounded(site.depth)));

    row = Some(match row {
      None => Row {
        model,
        variant,
        west_east: (bounds.min[0], bounds.max[0]),
        north_south: (bounds.min[2], bounds.max[2]),
        rise: bounds.max[1],
        plan,
        wall,
        gate,
      },
      Some(known) => {
        if known.plan != plan || known.wall != wall || known.gate != gate {
          return Err(Unmeasured(format!(
            "{name}: its plan, wall or gateway ({plan:?}, {wall:?}, {gate:?}) differs from \
             another seed's ({:?}, {:?}, {:?})",
            known.plan, known.wall, known.gate
          )));
        }

        Row {
          west_east: (
            known.west_east.0.min(bounds.min[0]),
            known.west_east.1.max(bounds.max[0]),
          ),
          north_south: (
            known.north_south.0.min(bounds.min[2]),
            known.north_south.1.max(bounds.max[2]),
          ),
          rise: known.rise.max(bounds.max[1]),
          ..known
        }
      }
    });
  }

  row.ok_or_else(|| Unmeasured(format!("{model}: no seeds to build it with")))
}

/// The row of one model that is the same wherever it stands.
///
/// # Errors
///
/// [`Unmeasured`] if the model has nothing in it.
fn model_row(model: &'static str, built: &models::Model) -> Result<Row, Unmeasured> {
  let Some(bounds) = built.bounds() else {
    return Err(Unmeasured(format!("{model}: nothing in its model")));
  };

  Ok(Row {
    model,
    variant: ANY,
    west_east: (bounds.min[0], bounds.max[0]),
    north_south: (bounds.min[2], bounds.max[2]),
    rise: bounds.max[1],
    plan: None,
    wall: None,
    gate: None,
  })
}

/// The row of one kind of building, the largest extent over the seeds.
///
/// # Errors
///
/// [`Unmeasured`] if a plan builds to nothing.
fn building_row(
  model: &'static str,
  kind: BuildingKind,
  style: &BuildingStyle,
) -> Result<Row, Unmeasured> {
  let mut row: Option<Row> = None;

  for seed in SEEDS {
    let next = model_row(
      model,
      &BuildingPlan::of(kind, seed, style).model(Detail::stock(Lod::Near)),
    )?;

    row = Some(match row {
      None => next,
      Some(known) => Row {
        west_east: (
          known.west_east.0.min(next.west_east.0),
          known.west_east.1.max(next.west_east.1),
        ),
        north_south: (
          known.north_south.0.min(next.north_south.0),
          known.north_south.1.max(next.north_south.1),
        ),
        rise: known.rise.max(next.rise),
        ..known
      },
    });
  }

  row.ok_or_else(|| Unmeasured(format!("{model}: no seeds to build it with")))
}

/// Every row of the table, in the order it is written: settlements, the harbour, the
/// lone landmarks, and the two buildings a rule stands beside a settlement.
///
/// # Errors
///
/// [`Unmeasured`] naming the first layout that could not be measured.
pub(crate) fn rows() -> Result<Vec<Row>, Unmeasured> {
  let mut rows = Vec::new();

  for climate in CLIMATES {
    rows.push(site_row("town", climate.id(), |seed| {
      Site::town(seed, climate)
    })?);
  }

  for climate in CLIMATES {
    rows.push(site_row("village", climate.id(), |seed| {
      Site::village(seed, climate)
    })?);
  }

  rows.push(site_row("keep", ANY, Site::keep)?);
  rows.push(site_row("citadel", ANY, Site::citadel)?);
  rows.push(site_row("harbour", ANY, Site::harbour)?);

  let near = Detail::stock(Lod::Near);

  for (model, monument) in [
    ("shrine", Monument::Shrine),
    ("cave", Monument::CaveMouth),
    ("ruins", Monument::Ruins),
    ("menhir", Monument::Menhir),
    ("waystone", Monument::Waystone),
  ] {
    rows.push(model_row(model, &monument.model(near))?);
  }

  rows.push(building_row(
    "windmill",
    BuildingKind::Windmill,
    &BuildingStyle::MILL,
  )?);
  rows.push(building_row(
    "lighthouse",
    BuildingKind::Lighthouse,
    &BuildingStyle::LIGHTHOUSE,
  )?);

  Ok(rows)
}

/// The table as the text of `metadata/site-footprints.json`: one row to a line, every
/// length in metres to the centimetre, so that the same models always write the same
/// bytes.
///
/// # Errors
///
/// [`Unmeasured`] naming the first layout that could not be measured.
pub(crate) fn table_text() -> Result<String, Unmeasured> {
  let mut text = String::new();
  let rows = rows()?;

  text.push_str("{\n");
  text.push_str(
    "  \"about\": \"The ground each site covers, measured from the model library. Written by \
     `cargo run -p models --example site_footprints -- --write ../metadata/site-footprints.json` \
     (from native/); `cargo test -p models --test site_footprints` fails when it is out of step. \
     Do not edit by hand.\",\n",
  );
  text.push_str(
    "  \"frame\": \"Metres from the layout's own origin: x east, z south, its front (a \
     settlement's gate) facing south. west/east are the least and greatest x of anything in it, \
     north/south the least and greatest z, rise how high its tallest part stands above its \
     ground. plan is the ground a settlement is laid out on, over \
     its wall, centred on the origin. gate.at is the middle of the gateway along the south \
     wall.\",\n",
  );

  let _ = writeln!(text, "  \"seedsSampled\": {},", SEEDS.len());

  text.push_str("  \"footprints\": [\n");

  for (at, row) in rows.iter().enumerate() {
    let _ = write!(
      text,
      "    {{ \"model\": \"{}\", \"variant\": \"{}\", \"westMeters\": {}, \"eastMeters\": {}, \
       \"northMeters\": {}, \"southMeters\": {}, \"riseMeters\": {}",
      row.model,
      row.variant,
      written(row.west_east.0),
      written(row.west_east.1),
      written(row.north_south.0),
      written(row.north_south.1),
      written(row.rise),
    );

    if let Some((width, depth)) = row.plan {
      let _ = write!(
        text,
        ", \"plan\": {{ \"widthMeters\": {}, \"depthMeters\": {} }}",
        written(width),
        written(depth)
      );
    }

    if let Some((thickness, height)) = row.wall {
      let _ = write!(
        text,
        ", \"wall\": {{ \"thicknessMeters\": {}, \"heightMeters\": {} }}",
        written(thickness),
        written(height)
      );
    }

    if let Some((middle, width)) = row.gate {
      let _ = write!(
        text,
        ", \"gate\": {{ \"side\": \"south\", \"atMeters\": {}, \"widthMeters\": {} }}",
        written(middle),
        written(width)
      );
    }

    text.push_str(if at + 1 < rows.len() { " },\n" } else { " }\n" });
  }

  text.push_str("  ]\n}\n");
  Ok(text)
}
