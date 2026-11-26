//! Where the JavaScript rules throw, the ports answer an error that names the offending
//! value and what was expected.

use super::support::MadeUpWorld;
use rules::RulesError;
use rules::interiors::climate::climate_around;
use rules::whereabouts::whereabouts;

/// A point the made-up world has terrain at, in tiles, and one that is not a number.
const SOMEWHERE: f64 = 3.5;
/// See [`SOMEWHERE`].
const NOWHERE: f64 = f64::NAN;

#[test]
fn a_point_that_is_not_finite_is_refused_by_name() {
  let world = MadeUpWorld::read();
  let error = whereabouts(&world.manifest, &world.sampler(), SOMEWHERE, NOWHERE, 0.0).unwrap_err();

  assert!(matches!(error, RulesError::NoTerrainThere { .. }));
  assert_eq!(
    error.to_string(),
    "no terrain at (3.5, NaN): both coordinates must be finite numbers"
  );
}

#[test]
fn a_terrain_the_manifest_does_not_list_is_refused_by_number() {
  let world = MadeUpWorld::read();
  let mut manifest = world.manifest.clone();

  manifest.terrains.clear();

  let error = climate_around(&manifest, &world.sampler(), SOMEWHERE, SOMEWHERE).unwrap_err();

  assert!(matches!(
    error,
    RulesError::TerrainNotListed { listed: 0, .. }
  ));
  assert!(
    error
      .to_string()
      .ends_with(", and the manifest lists only 0 terrains"),
    "{error}"
  );
}

#[test]
fn a_refusal_writes_its_numbers_as_the_javascript_range_error_does() {
  // What a template string gives for these four: `Infinity`, `-Infinity`, `1e+21` and
  // `1e-7`, and `0` for negative zero. Rust's own `{}` gives `inf`, `-inf`, the digits
  // written out and `-0`.
  let terrain = RulesError::NoTerrainThere {
    x: f64::INFINITY,
    y: 1e21,
  };
  let speed = RulesError::NoSpeedClassThere {
    x: 1e-7,
    y: f64::NEG_INFINITY,
  };
  let materials = RulesError::NoMaterialThere {
    vertex: -0.0,
    held: 96,
  };

  assert_eq!(
    terrain.to_string(),
    "no terrain at (Infinity, 1e+21): both coordinates must be finite numbers"
  );
  assert_eq!(
    speed.to_string(),
    "no speed class at (1e-7, -Infinity): both coordinates must be finite numbers"
  );
  assert_eq!(
    materials.to_string(),
    "no materials at vertex 0, expected a whole number below 96"
  );
}
