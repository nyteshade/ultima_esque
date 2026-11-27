//! Tests that the quality setting scales every model's budget, so the game can spend
//! what the hardware allows.

use models::{Detail, Lod, model_names, named_model};

use crate::families::TREES;
use crate::support::real;

/// The qualities each model is built at: half the stock budget, stock, and double.
const QUALITIES: [f64; 3] = [0.5, 1.0, 2.0];

/// The least by which a model's triangles up close must grow from half quality to
/// double, as a ratio: one and a half. Quality scales scattered things in proportion
/// (fourfold over this range) and round things by its square root (twofold); a model
/// made mostly of flat boards gains least, and one that gains under a half as much
/// again is not listening to the setting.
const LEAST_GROWTH: f64 = 1.5;

/// The fewest triangles a model must have up close at stock quality before its growth
/// is held to [`LEAST_GROWTH`]: a thing of a few hundred triangles (a rug, a slab of
/// paving) has nothing round or scattered to scale.
const SCALED_FROM: usize = 1_000;

/// Fails, listing every offender, unless each model whose catalog name `belongs` has
/// more triangles up close at each higher quality, and at least `fewest` were built.
fn assert_family_scales_with_quality(belongs: impl Fn(&str) -> bool, fewest: usize) {
  let (mut found, mut built) = (Vec::new(), 0);

  for name in model_names().into_iter().filter(|name| belongs(name)) {
    let counts = QUALITIES.map(|quality| {
      named_model(&name, Detail::new(Lod::Near, quality))
        .expect("a catalog name builds")
        .triangle_count()
    });

    built += 1;

    if counts[0] > counts[1] || counts[1] > counts[2] {
      found.push(format!(
        "{name}: triangles do not rise with quality: {counts:?}"
      ));
    } else if counts[1] >= SCALED_FROM && real(counts[2]) < LEAST_GROWTH * real(counts[0]) {
      found.push(format!("{name}: quality hardly changes it: {counts:?}"));
    }
  }

  assert!(
    found.is_empty(),
    "{} models:\n{}",
    found.len(),
    found.join("\n")
  );
  assert!(built >= fewest, "only {built} models built");
}

#[test]
fn trees_scale_with_quality() {
  assert_family_scales_with_quality(|name| TREES.contains(&name), 13);
}

#[test]
fn ground_props_scale_with_quality() {
  assert_family_scales_with_quality(
    |name| name.starts_with("prop/") && !TREES.contains(&name),
    17,
  );
}

#[test]
fn furniture_scale_with_quality() {
  assert_family_scales_with_quality(|name| name.starts_with("furniture/"), 30);
}

#[test]
fn landmarks_scale_with_quality() {
  assert_family_scales_with_quality(|name| name.starts_with("landmark/"), 10);
}

#[test]
fn yard_things_scale_with_quality() {
  assert_family_scales_with_quality(|name| name.starts_with("yard/"), 13);
}

#[test]
fn buildings_scale_with_quality() {
  assert_family_scales_with_quality(|name| name.starts_with("building/"), 20);
}

#[test]
fn dungeons_scale_with_quality() {
  assert_family_scales_with_quality(|name| name.starts_with("dungeon/"), 2);
}

// A settlement is the sum of its parts, each of which is here in its own right.
