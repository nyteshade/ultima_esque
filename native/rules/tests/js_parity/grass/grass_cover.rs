//! `rules::grass::GrassCover` and `cover_bounds` against `renderer/grass/grass-cover.js`,
//! over the made-up world with the materials `grass.json` carries.
//!
//! Where a clump roots, how it is turned and how large it is are bit for bit. Its tint is
//! made from colours read into linear light with `Math.pow`, so the `tints` group is
//! compared within the one tolerance of `Fixture::check_close`.

use super::super::support::refusal;
use super::grass_world::{grass_world, tall_world};
use super::plane::whole;
use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::grass::{
  BOUNDS_SHARE, CELL, COVER_KINDS, CellCover, FRESH, GREEN_CROP, GrassCell, GrassCover, PETALS,
  RIPE_CROP, TALLEST, cover_bounds,
};

/// Cases in the `scatter` group of `grass.json`, as `npm run fixtures` reports them.
const SCATTER_CASES: usize = 2742;
/// Cases in the `tallWorld` group.
const TALL_WORLD_CASES: usize = 264;
/// Cases in the `tileSizes` group.
const TILE_SIZE_CASES: usize = 1476;
/// Cases in the `clumps` group, and in the `tints` group.
const WRITTEN_CASES: usize = 177;
/// Cases in the `coverBounds` group.
const BOUNDS_CASES: usize = 40;
/// Cases in the `seaLevels` group.
const SEA_LEVEL_CASES: usize = 600;
/// Cases in the `grassCell` group.
const CELL_CASES: usize = 15;

/// A list of numbers as JavaScript writes it.
fn numbers<const N: usize>(values: [f64; N]) -> JsValue {
  values.into_iter().map(JsValue::from).collect()
}

/// Of a cell's clumps, the ones the fixture writes out in full for a kind of ground
/// cover: every one of so many, as its `WRITTEN_EVERY` says.
fn written(kind: &JsValue, grown: &CellCover) -> impl Iterator<Item = rules::grass::CoverClump> {
  let every = Fixture::tracked("grass")
    .extra("constants")
    .field("WRITTEN_EVERY")
    .list()[kind.count() as usize]
    .count() as usize;

  grown.clumps.clone().into_iter().step_by(every)
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("grass").group_names(),
    [
      "bladeBend",
      "cells",
      "clumps",
      "coverBounds",
      "grassCell",
      "grassFade",
      "grassGust",
      "grassPush",
      "grassSway",
      "grassTread",
      "scatter",
      "seaLevels",
      "tallWorld",
      "tileSizes",
      "tints"
    ]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("grass").extra("constants");
  let petals: Vec<String> = constants
    .field("PETALS")
    .list()
    .iter()
    .map(|petal| petal.text().to_owned())
    .collect();

  assert_eq!(petals, PETALS.map(hex_text));
  assert_eq!(constants.field("FRESH").text(), hex_text(FRESH));
  assert_eq!(constants.field("RIPE_CROP").text(), hex_text(RIPE_CROP));
  assert_eq!(constants.field("GREEN_CROP").text(), hex_text(GREEN_CROP));
  assert_eq!(constants.field("kinds").list().len(), COVER_KINDS.len());

  for (kind, listed) in COVER_KINDS.iter().zip(constants.field("kinds").list()) {
    let scale = listed.field("scale").list();

    assert_eq!(listed.field("name").text(), kind.name);
    assert_eq!(f64::from(kind.salt), listed.field("salt").number());

    for (value, listed) in [
      (kind.density, listed.field("density")),
      (kind.scale[0], &scale[0]),
      (kind.scale[1], &scale[1]),
    ] {
      assert_eq!(value.to_bits(), listed.number().to_bits(), "{}", kind.name);
    }
  }

  for (name, value) in [
    ("CELL", CELL),
    ("TALLEST", TALLEST),
    ("BOUNDS_SHARE", BOUNDS_SHARE),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

/// What grows in a cell, in short, as the fixture's `scatter` and `tallWorld` groups keep
/// it: how many clumps, the lowest root and the tallest reach, and each of a clump's five
/// exact numbers added up over the cell in order. A cell that is nowhere is refused, as
/// the JavaScript refuses it by throwing.
fn shortly(cover: &GrassCover<'_>, args: &[JsValue]) -> JsValue {
  cover
    .scatter(args[0].count() as usize, args[1].number(), args[2].number())
    .map_or_else(refusal, |grown| {
      grown.map_or(JsValue::Null, |grown| {
        let mut sums = [0.0; 5];

        for clump in &grown.clumps {
          let [east, up, south] = clump.root;

          for (sum, value) in sums
            .iter_mut()
            .zip([east, up, south, clump.turn, clump.scale])
          {
            *sum += value;
          }
        }

        JsValue::object([
          ("count", whole(grown.clumps.len())),
          ("low", grown.low.into()),
          ("high", grown.high.into()),
          ("sums", numbers(sums)),
        ])
      })
    })
}

#[test]
fn every_cell_of_the_map_grows_the_same_clumps_at_the_same_places() {
  let (made_up, world) = grass_world();
  let cover = GrassCover::new(&world, made_up.sampler()).unwrap();

  Fixture::tracked("grass").check("scatter", SCATTER_CASES, |args| shortly(&cover, args));
}

#[test]
fn a_world_taller_than_it_is_wide_grows_grass_in_its_south_and_none_in_its_north() {
  let (grids, world) = tall_world();
  let cover = GrassCover::new(&world, grids.sampler()).unwrap();

  Fixture::tracked("grass").check("tallWorld", TALL_WORLD_CASES, |args| shortly(&cover, args));
}

#[test]
fn larger_tiles_make_the_same_slopes_too_steep_to_grow_on() {
  let (made_up, world) = grass_world();

  Fixture::tracked("grass").check("tileSizes", TILE_SIZE_CASES, |args| {
    let mut sized = world.clone();

    sized.manifest.tile_size_meters = args[0].number();

    let cover = GrassCover::new(&sized, made_up.sampler()).unwrap();

    // The group is of grass alone, the first kind of ground cover.
    shortly(
      &cover,
      &[JsValue::from(0_u32), args[1].clone(), args[2].clone()],
    )
  });
}

#[test]
fn the_bare_beach_is_measured_from_the_worlds_sea_level() {
  let (made_up, world) = grass_world();

  Fixture::tracked("grass").check("seaLevels", SEA_LEVEL_CASES, |args| {
    let mut raised = world.clone();

    raised.manifest.sea_level = args[0].number();

    let cover = GrassCover::new(&raised, made_up.sampler()).unwrap();

    shortly(
      &cover,
      &[JsValue::from(0_u32), args[1].clone(), args[2].clone()],
    )
  });
}

#[test]
fn the_clumps_written_out_are_rooted_turned_and_sized_the_same() {
  let (made_up, world) = grass_world();
  let cover = GrassCover::new(&world, made_up.sampler()).unwrap();

  Fixture::tracked("grass").check("clumps", WRITTEN_CASES, |args| {
    cover
      .scatter(args[0].count() as usize, args[1].number(), args[2].number())
      .unwrap()
      .map_or(JsValue::Null, |grown| {
        JsValue::object([
          (
            "roots",
            written(&args[0], &grown)
              .map(|clump| numbers(clump.root))
              .collect(),
          ),
          (
            "shapes",
            written(&args[0], &grown)
              .map(|clump| numbers([clump.turn, clump.scale]))
              .collect(),
          ),
        ])
      })
  });
}

#[test]
fn the_clumps_written_out_are_tinted_the_same() {
  let (made_up, world) = grass_world();
  let cover = GrassCover::new(&world, made_up.sampler()).unwrap();

  Fixture::tracked("grass").check_close("tints", WRITTEN_CASES, |args| {
    cover
      .scatter(args[0].count() as usize, args[1].number(), args[2].number())
      .unwrap()
      .map_or(JsValue::Null, |grown| {
        written(&args[0], &grown)
          .map(|clump| numbers(clump.tint))
          .collect()
      })
  });
}

#[test]
fn a_cell_is_held_by_the_same_sphere() {
  Fixture::tracked("grass").check("coverBounds", BOUNDS_CASES, |args| {
    let cell = GrassCell {
      width: args[2].number(),
      depth: args[3].number(),
    };
    let bounds = cell.bounds(args[0].number(), args[1].number());
    let [x, y, z] = bounds.middle;

    JsValue::object([
      ("x", x.into()),
      ("y", y.into()),
      ("z", z.into()),
      ("radius", bounds.radius.into()),
    ])
  });
}

#[test]
fn a_cell_of_the_size_wanted_is_held_as_the_older_call_says() {
  assert_eq!(cover_bounds(2.0, 5.0), GrassCell::WANTED.bounds(2.0, 5.0));
  assert_eq!(
    [GrassCell::WANTED.width, GrassCell::WANTED.depth],
    [CELL; 2]
  );
}

#[test]
fn a_cell_is_fitted_to_the_map_so_that_the_cells_repeat_with_it() {
  Fixture::tracked("grass").check("grassCell", CELL_CASES, |args| {
    let tile = args[2].number();
    let cell = GrassCell::fitting(args[0].number() * tile, args[1].number() * tile);

    numbers([cell.width, cell.depth])
  });
}

#[test]
fn a_kind_of_ground_cover_there_is_none_of_grows_nothing() {
  let (made_up, world) = grass_world();
  let cover = GrassCover::new(&world, made_up.sampler()).unwrap();

  assert_eq!(cover.scatter(COVER_KINDS.len(), 3.0, 4.0).unwrap(), None);
}
