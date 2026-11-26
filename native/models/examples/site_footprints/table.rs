//! The table of site footprints: the ground each thing that the world must make room for
//! covers, measured from the models themselves. `tools/worldgen` reads the table to
//! choose sites and `tools/precompute` reads it to level them, so neither holds a size of
//! its own. `main.rs` writes the table; `tests/site_footprints.rs` holds the written one
//! to what this builds, so a layout that grows fails a test until the table is written
//! again and the world sited again.

use std::fmt::Write as _;

use models::{
  BuildingKind, BuildingPlan, BuildingStyle, Collider, Detail, Lod, Modelled, Monument, Site,
  SiteThing, WALKER_RADIUS,
};
use rules::interiors::climate::Climate;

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

/// Spacing of the points a gateway is measured at, in metres: a centimetre, the table's
/// own precision.
const SCAN: f64 = 0.01;

/// Spacing of the lines across a gateway it is measured along, in metres.
const SCAN_LINES: f64 = 0.05;

/// How far outside the outermost stone of a gateway, and inside its innermost, the
/// measuring goes on, in metres: a step, so the way in and the way out are measured too.
const SCAN_BEYOND: f64 = 0.5;

/// A collider whose underside is at least this far above the ground does not stop a
/// walker, in metres: an arch over a gate. Same value as in `tests/library/sites.rs`.
const OVERHEAD: f64 = 1.0;

/// The table's precision, in metres: a centimetre.
const PRECISION: f64 = 0.01;

/// The ground one thing covers, in its own frame: metres east (x) and south (z) of its
/// origin, front to the south.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
  /// The model's name as the world's manifest gives it (`town`, `cave`) or, for what a
  /// rule sites beside a settlement, its plain name (`harbour`, `windmill`).
  pub model: &'static str,
  /// The climate it is built for, or `any`.
  pub variant: &'static str,
  /// The least and greatest x of anything in it.
  pub west_east: (f64, f64),
  /// The least and greatest z of anything in it.
  pub north_south: (f64, f64),
  /// For a settlement: the size of the ground it is laid out on, over its wall.
  pub plan: Option<(f64, f64)>,
  /// For a walled settlement: the wall's thickness and its height.
  pub wall: Option<(f64, f64)>,
  /// For a walled settlement: where the middle of its gateway is along the south wall
  /// (x), and the gateway's clear width.
  pub gate: Option<(f64, f64)>,
}

/// What can go wrong measuring a layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unmeasured(pub String);

impl std::fmt::Display for Unmeasured {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(&self.0)
  }
}

impl std::error::Error for Unmeasured {}

/// A length rounded to the table's precision.
fn rounded(length: f64) -> f64 {
  let cents = (length / PRECISION).round();

  // No "-0": a zero is written as 0.
  if cents == 0.0 { 0.0 } else { cents * PRECISION }
}

/// A length as the table writes it: metres to the centimetre, with no trailing zeros.
fn written(length: f64) -> String {
  let text = format!("{:.2}", rounded(length));
  let text = text.trim_end_matches('0').trim_end_matches('.');

  if text == "-0" {
    "0".to_owned()
  } else {
    text.to_owned()
  }
}

/// True where something at ground level stops a point.
fn stopped(colliders: &[Collider], x: f64, z: f64) -> bool {
  colliders
    .iter()
    .any(|collider| collider.base < OVERHEAD && collider.blocks(x, z, 0.0))
}

/// The clear stretch of the line across the gateway at `z` that holds `x`: its two ends,
/// no further out than `reach` either way. `None` if `x` itself is stopped.
fn clear_about(colliders: &[Collider], x: f64, z: f64, reach: f64) -> Option<(f64, f64)> {
  if stopped(colliders, x, z) {
    return None;
  }

  let (mut low, mut high) = (x, x);

  while low - SCAN > x - reach && !stopped(colliders, low - SCAN, z) {
    low -= SCAN;
  }

  while high + SCAN < x + reach && !stopped(colliders, high + SCAN, z) {
    high += SCAN;
  }

  Some((low, high))
}

/// Measures a walled settlement's gateway from its collision outlines: where the middle
/// of the way through is along the south wall, and its least clear width from a step
/// outside the outermost stone beside it to a step inside the innermost.
///
/// # Errors
///
/// [`Unmeasured`] if the wall's gap is stopped up, or a walker cannot go straight
/// through it.
fn gateway(name: &str, site: &Site, colliders: &[Collider]) -> Result<Option<(f64, f64)>, Unmeasured> {
  let Some(wall) = site.parts.iter().find_map(|part| match &part.thing {
    SiteThing::Wall(wall) => Some(*wall),
    _ => None,
  }) else {
    return Ok(None);
  };
  let face = wall.half_depth;
  // A gatehouse stands in the gap: the way through is as long as it is.
  let (mut outer, mut inner) = (face, face - wall.thickness);

  for (plan, part) in site.buildings() {
    if plan.kind == BuildingKind::Gatehouse {
      let (_, half_z) = plan.footprint.half_extent();

      outer = outer.max(part.z + half_z);
      inner = inner.min(part.z - half_z);
    }
  }

  // The widest clear stretch of the wall's own line inside its gap is the gateway.
  let line = face - wall.thickness / 2.0;
  let mut widest: Option<(f64, f64)> = None;
  let mut x = wall.gap.0;

  while x <= wall.gap.1 {
    if let Some((low, high)) = clear_about(colliders, x, line, wall.gap.1 - wall.gap.0) {
      if widest.is_none_or(|(from, to)| high - low > to - from) {
        widest = Some((low, high));
      }

      x = high + SCAN;
    }

    x += SCAN;
  }

  let Some((low, high)) = widest else {
    return Err(Unmeasured(format!(
      "{name}: the gap in its wall is stopped up from end to end"
    )));
  };
  let middle = f64::midpoint(low, high);
  let mut width = high - low;
  let mut z = outer + SCAN_BEYOND;

  while z >= inner - SCAN_BEYOND {
    let Some((from, to)) = clear_about(colliders, middle, z, width) else {
      return Err(Unmeasured(format!(
        "{name}: the way through its gate is stopped at z = {}",
        written(z)
      )));
    };

    // The way through is as wide as its narrowest place either side of the middle.
    width = width.min(2.0 * (middle - from).min(to - middle));
    z -= SCAN_LINES;
  }

  if width < 2.0 * WALKER_RADIUS {
    return Err(Unmeasured(format!(
      "{name}: its gateway is {} m wide, too narrow for a walker of {} m",
      written(width),
      written(2.0 * WALKER_RADIUS)
    )));
  }

  Ok(Some((middle, width)))
}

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
pub fn rows() -> Result<Vec<Row>, Unmeasured> {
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
pub fn table_text() -> Result<String, Unmeasured> {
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
     north/south the least and greatest z. plan is the ground a settlement is laid out on, over \
     its wall, centred on the origin. gate.at is the middle of the gateway along the south \
     wall.\",\n",
  );

  let _ = writeln!(text, "  \"seedsSampled\": {},", SEEDS.len());

  text.push_str("  \"footprints\": [\n");

  for (at, row) in rows.iter().enumerate() {
    let _ = write!(
      text,
      "    {{ \"model\": \"{}\", \"variant\": \"{}\", \"westMeters\": {}, \"eastMeters\": {}, \
       \"northMeters\": {}, \"southMeters\": {}",
      row.model,
      row.variant,
      written(row.west_east.0),
      written(row.west_east.1),
      written(row.north_south.0),
      written(row.north_south.1),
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
