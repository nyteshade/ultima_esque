//! `rules::ground_color` against `renderer/terrain/ground-color.js`, over a made-up world
//! whose materials the fixture carries.

use super::support::{blank_manifest, refusal, terrain};
use fixture_support::{Fixture, JsValue};
use rules::RulesError;
use rules::color::Rgb;
use rules::{GroundPalette, ground_color};
use world::{Manifest, World};

/// Cases in the `groundColor` group of `ground-color.json`, as `npm run fixtures` reports
/// them.
const GROUND_COLOR_CASES: usize = 1944;
/// Cases in the `seaLevels` group: three sea levels, four vertices, nine heights and two
/// slopes.
const SEA_LEVEL_CASES: usize = 216;

/// Three numbers as the list JavaScript writes them in.
fn triple(values: Rgb) -> JsValue {
  values.into_iter().map(JsValue::from).collect()
}

/// A terrain index as JavaScript's `findIndex` answers: -1 when there is none.
fn found(index: Option<usize>) -> JsValue {
  index.map_or(JsValue::from(-1), |index| {
    JsValue::from(u32::try_from(index).unwrap())
  })
}

/// The made-up world of `tools/fixtures/ground-world.mjs`: only its materials and the
/// sizes and terrains the rule reads.
fn ground_world() -> World {
  let world = Fixture::tracked("ground-color").extra("world");
  let bytes = |name: &str| world.field(name).list().iter().map(JsValue::byte).collect();
  let manifest = Manifest {
    width_tiles: world.field("widthTiles").count(),
    height_tiles: world.field("heightTiles").count(),
    tile_size_meters: world.field("tileSizeMeters").number(),
    vertices_per_tile: world.field("verticesPerTile").count(),
    vertex_width: world.field("vertexWidth").count(),
    vertex_height: world.field("vertexHeight").count(),
    terrains: world
      .field("terrains")
      .list()
      .iter()
      .map(|entry| terrain(entry.field("id").text(), entry.field("color").text()))
      .collect(),
    ..blank_manifest()
  };

  World {
    manifest,
    heights: Vec::new(),
    material_ids: bytes("materialIds"),
    material_weights: bytes("materialWeights"),
    blocked: Vec::new(),
    speed: Vec::new(),
    props: Vec::new(),
  }
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("ground-color").group_names(),
    ["createGroundPalette", "groundColor", "seaLevels"]
  );
}

#[test]
fn the_palette_holds_the_same_colours_and_kinds_of_ground() {
  let world = ground_world();
  let palette = GroundPalette::new(&world.manifest).unwrap();

  // Compared within the one tolerance: a colour is made linear with `Math.pow`.
  Fixture::tracked("ground-color").check_close("createGroundPalette", 1, |_| {
    JsValue::object([
      (
        "terrain",
        palette.terrain.iter().copied().map(triple).collect(),
      ),
      (
        "surface",
        palette
          .surface
          .iter()
          .map(|made| JsValue::from(made.number()))
          .collect(),
      ),
      ("molten", found(palette.molten)),
      ("road", found(palette.road)),
      ("bog", found(palette.bog)),
      ("farm", found(palette.farm)),
      ("fallow", triple(palette.fallow)),
      ("mud", triple(palette.mud)),
      ("track", triple(palette.track)),
      ("sand", triple(palette.sand)),
      ("deep", triple(palette.deep)),
      ("rock", triple(palette.rock)),
      ("snow", triple(palette.snow)),
      ("dry", triple(palette.dry)),
      ("wet", triple(palette.wet)),
      ("foam", triple(palette.foam)),
    ])
  });
}

#[test]
fn the_shore_the_seabed_and_the_snow_go_with_the_worlds_sea_level() {
  let world = ground_world();
  let palette = GroundPalette::new(&world.manifest).unwrap();

  Fixture::tracked("ground-color").check_close("seaLevels", SEA_LEVEL_CASES, |args| {
    let mut raised = world.clone();

    raised.manifest.sea_level = args[0].number();

    let ground = ground_color(
      &raised,
      &palette,
      args[1].number(),
      args[2].number(),
      args[3].number(),
    );

    ground.map_or_else(refusal, |ground| {
      JsValue::object([
        ("color", triple(ground.color)),
        (
          "surface",
          ground.surface.into_iter().map(JsValue::from).collect(),
        ),
      ])
    })
  });
}

#[test]
fn ground_color_paints_the_same_growth_shore_furrows_rock_snow_and_seabed() {
  let world = ground_world();
  let palette = GroundPalette::new(&world.manifest).unwrap();

  // Compared within the one tolerance: the palette, the seabed (`Math.pow`) and the
  // bands of rock (`Math.sin`) differ from V8's in the last place.
  Fixture::tracked("ground-color").check_close("groundColor", GROUND_COLOR_CASES, |args| {
    let ground = ground_color(
      &world,
      &palette,
      args[0].number(),
      args[1].number(),
      args[2].number(),
    );

    // A vertex off the grid is refused, as the JavaScript refuses it by throwing.
    ground.map_or_else(refusal, |ground| {
      JsValue::object([
        ("color", triple(ground.color)),
        (
          "surface",
          ground.surface.into_iter().map(JsValue::from).collect(),
        ),
      ])
    })
  });
}

#[test]
fn a_vertex_off_the_grid_and_a_terrain_the_palette_lacks_are_refused() {
  let world = ground_world();
  let palette = GroundPalette::new(&world.manifest).unwrap();
  let mut short = palette.clone();

  short.terrain.truncate(1);
  short.surface.truncate(1);

  let held = world.material_ids.len() / 4;
  let refused = |world: &World, vertex: f64| {
    ground_color(world, &palette, vertex, 1.0, 1.0)
      .unwrap_err()
      .to_string()
  };

  assert!(matches!(
    ground_color(&world, &palette, 1e12, 1.0, 1.0),
    Err(RulesError::NoMaterialThere { .. })
  ));
  // The same words as the JavaScript's `RangeError`, held to in tests/rule-edges.test.mjs.
  assert_eq!(
    refused(&world, 0.25),
    format!("no materials at vertex 0.25, expected a whole number below {held}")
  );
  assert_eq!(
    refused(&world, f64::NAN),
    format!("no materials at vertex NaN, expected a whole number below {held}")
  );
  assert_eq!(
    refused(&world, -1.0),
    format!("no materials at vertex -1, expected a whole number below {held}")
  );

  // A grid cut short holds fewer vertices, whichever of its two halves is the short one.
  let mut few_ids = ground_world();
  let mut few_weights = ground_world();

  few_ids.material_ids.truncate(4 * 10 + 3);
  few_weights.material_weights.truncate(4 * 10 + 3);

  for cut in [&few_ids, &few_weights] {
    assert_eq!(
      refused(cut, 10.0),
      "no materials at vertex 10, expected a whole number below 10"
    );
    assert!(ground_color(cut, &palette, 9.0, 1.0, 1.0).is_ok());
  }

  assert!((0..200).any(|vertex| matches!(
    ground_color(&world, &short, f64::from(vertex), 1.0, 1.0),
    Err(RulesError::TerrainNotListed { listed: 1, .. })
  )));
  assert!((0..200).any(|vertex| {
    ground_color(&world, &short, f64::from(vertex), 1.0, 1.0).is_err_and(|error| {
      error
        .to_string()
        .ends_with(", and the manifest lists only 1 terrains")
    })
  }));
}

#[test]
fn a_colour_that_is_not_hex_is_refused() {
  let mut manifest = ground_world().manifest;

  manifest.terrains[2].color = "sand".to_owned();

  assert!(matches!(
    GroundPalette::new(&manifest),
    Err(RulesError::World(_))
  ));
}
