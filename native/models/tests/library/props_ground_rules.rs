//! Tests of what the second pass asks of the small props: their budgets, a shrub's
//! closure, what sways and what glows, and each plant's proportions.

use models::{Lod, PROP_VARIANTS, PropSpecies, Surface};

use crate::props_ground::{GROUND, built};
use crate::silhouette::{Looking, Silhouette};

/// The least and most triangles each kind of small prop may have up close at the stock
/// quality: the second pass's budgets (shrubs 10,000-40,000; fern, kelp, corals, cactus
/// and haystack 5,000-30,000; rocks 3,000-15,000; grasses 300-1,500), with the boulder
/// allowed a little over the rocks' since it is three times their size.
const BUDGETS: [(PropSpecies, usize, usize); 17] = [
  (PropSpecies::FernA, 5_000, 30_000),
  (PropSpecies::CactusA, 5_000, 30_000),
  (PropSpecies::KelpA, 5_000, 30_000),
  (PropSpecies::CoralA, 5_000, 30_000),
  (PropSpecies::CoralB, 5_000, 30_000),
  (PropSpecies::ShrubA, 10_000, 40_000),
  (PropSpecies::ShrubB, 10_000, 45_000),
  (PropSpecies::RockA, 3_000, 15_000),
  (PropSpecies::RockB, 3_000, 15_000),
  (PropSpecies::BoulderA, 3_000, 17_000),
  (PropSpecies::EmberRockA, 3_000, 15_000),
  (PropSpecies::TuftA, 300, 1_500),
  (PropSpecies::TuftB, 300, 1_500),
  (PropSpecies::DryTuftA, 300, 1_500),
  (PropSpecies::ReedA, 300, 1_500),
  (PropSpecies::WheatA, 300, 1_500),
  (PropSpecies::HaystackA, 5_000, 30_000),
];

#[test]
fn every_small_prop_spends_its_budget_up_close_and_no_more() {
  let mut checked = 0;

  for (species, least, most) in BUDGETS {
    for variant in 0..PROP_VARIANTS {
      let count = built(species, variant, Lod::Near).triangle_count();

      assert!(
        (least..=most).contains(&count),
        "{} #{variant} has {count} triangles up close, not {least}-{most}",
        species.model_id()
      );
      checked += 1;
    }
  }

  assert_eq!(checked, 17 * 8, "individuals checked");
}

/// The least share of the box round a shrub that it must cover, seen from the south,
/// the east and above: a ball covers 0.785 of its box, a shrub's head is four fifths
/// of its height on a leg of bare stems (0.63), and its edge is ragged. A head one could
/// see through would cover a third.
const SHRUB_CLOSURE: f64 = 0.5;

/// Side of the cells a shrub's closure is measured on, in metres: half a leaf.
const CLOSURE_CELL: f64 = 0.02;

#[test]
fn a_shrub_is_a_closed_mass_of_leaves_from_every_side() {
  let mut looked = 0;

  for species in [PropSpecies::ShrubA, PropSpecies::ShrubB] {
    for variant in 0..PROP_VARIANTS {
      let leaves = built(species, variant, Lod::Near);
      let bounds = leaves.bounds().expect("a shrub has leaves");
      let [wide, tall, deep] = bounds.size();

      for (looking, across) in [
        (Looking::South, wide * tall),
        (Looking::East, deep * tall),
        (Looking::Above, wide * deep),
      ] {
        let covered = Silhouette::of(&leaves, looking, CLOSURE_CELL, &bounds).area() / across;

        // Three clumps side by side leave the corners of their shared box empty.
        let least = if species == PropSpecies::ShrubB {
          SHRUB_CLOSURE * 0.75
        } else {
          SHRUB_CLOSURE
        };

        assert!(
          covered >= least,
          "{} #{variant} covers {covered:.2} of its box seen {looking:?}",
          species.model_id()
        );
        looked += 1;
      }
    }
  }

  assert_eq!(looked, 2 * 8 * 3, "views measured");
}

#[test]
fn kelp_sways_from_a_fixed_holdfast_and_only_the_ember_rock_glows() {
  for variant in 0..PROP_VARIANTS {
    let kelp = built(PropSpecies::KelpA, variant, Lod::Near);
    let top = kelp.bounds().expect("corners").max[1];
    let corners = || kelp.solid.vertices.iter().chain(&kelp.sheets.vertices);
    let held = corners()
      .filter(|vertex| f64::from(vertex.position[1]) < top * 0.05)
      .fold(0.0_f32, |most, vertex| most.max(vertex.wind));
    let free = corners().fold(0.0_f32, |most, vertex| most.max(vertex.wind));

    assert!(held < 0.01, "kelp #{variant} moves {held} at its holdfast");
    assert!(free > 0.95, "kelp #{variant} moves only {free} at its top");
  }

  for (species, _) in GROUND {
    for lod in [Lod::Near, Lod::Middle] {
      let glows = built(species, 0, lod)
        .solid
        .vertices
        .iter()
        .any(|vertex| vertex.surface == Surface::Glow);

      assert_eq!(
        glows,
        species == PropSpecies::EmberRockA,
        "{} at {lod:?}",
        species.model_id()
      );
    }
  }
}

/// How wide each kind of small plant may be for its height at the reference size, least
/// and most: a male fern's shuttlecock is 1.2-2 times as wide as high, a saguaro with
/// arms a quarter to a half, a staghorn thicket and a brain coral wider than high, a
/// reed clump and a wheat clump a quarter to two thirds, a round rick about 0.85.
const PROPORTIONS: [(PropSpecies, f64, f64); 7] = [
  (PropSpecies::FernA, 1.2, 2.2),
  (PropSpecies::CactusA, 0.2, 0.6),
  (PropSpecies::CoralA, 1.0, 2.3),
  (PropSpecies::CoralB, 1.3, 2.4),
  (PropSpecies::ReedA, 0.25, 0.7),
  (PropSpecies::WheatA, 0.25, 0.7),
  (PropSpecies::HaystackA, 0.75, 1.0),
];

#[test]
fn a_small_plant_is_as_wide_for_its_height_as_the_real_one() {
  let mut checked = 0;

  for (species, least, most) in PROPORTIONS {
    for variant in 0..PROP_VARIANTS {
      let bounds = built(species, variant, Lod::Near)
        .bounds()
        .expect("corners");
      let [wide, _, deep] = bounds.size();
      let share = wide.max(deep) / bounds.max[1];

      assert!(
        (least..=most).contains(&share),
        "{} #{variant} is {share:.2} times as wide as high, not {least}-{most}",
        species.model_id()
      );
      checked += 1;
    }
  }

  assert_eq!(checked, 7 * 8, "individuals checked");
}
