//! Tests of the trees and deadwood.

use models::{Detail, Lod, Modelled, PROP_VARIANTS, Prop, PropSpecies};

use crate::support::assert_sound;

/// The species the tree area builds, each with the fewest triangles its near level may
/// have: the floor of the budget it was given. A big tree is given 80,000 to 200,000,
/// which is what it takes to close a crown with leaves of their true size; the palm,
/// whose crown is thirty fronds, 25,000; the dead tree, the log and the stump what
/// their bark's ridges and cut faces take; the toadstools what their gills take.
pub(crate) const TREES: [(PropSpecies, usize); 13] = [
  (PropSpecies::ConiferA, 80_000),
  (PropSpecies::ConiferB, 80_000),
  (PropSpecies::ConiferSnowA, 80_000),
  (PropSpecies::BroadleafA, 80_000),
  (PropSpecies::BroadleafB, 80_000),
  (PropSpecies::JungleA, 80_000),
  (PropSpecies::AcaciaA, 80_000),
  (PropSpecies::PalmA, 25_000),
  (PropSpecies::DeadTreeA, 5_000),
  (PropSpecies::LogA, 5_000),
  (PropSpecies::StumpA, 3_000),
  (PropSpecies::ToadstoolA, 1_500),
  (PropSpecies::ToadstoolB, 1_500),
];

/// The most triangles a tree may have up close at stock quality: what the brief gives
/// the biggest trees, and a tenth over.
const NEAR_MOST: usize = 220_000;

/// The individuals of each species the tests build: the first, the second and the last.
const VARIANTS: [u32; 3] = [0, 1, PROP_VARIANTS - 1];

/// The most triangles the horizon's stand-in may have.
const HORIZON_MOST: usize = 100;

/// How far a built model's height may be from its reference height, in metres: a
/// millimetre, far above the rounding of the `f32` its corners are stored in.
const HEIGHT_SLACK: f64 = 1e-3;

#[test]
fn every_tree_at_every_level_is_a_sound_mesh_with_something_in_it() {
  let mut built = 0;

  for (species, _) in TREES {
    for variant in VARIANTS {
      for lod in Lod::ALL {
        let model = Prop { species, variant }.model(Detail::stock(lod));

        assert_sound(&format!("{species:?} #{variant} at {lod:?}"), &model);
        assert!(
          model.triangle_count() > 0,
          "{species:?} #{variant} at {lod:?} is empty"
        );
        built += 1;
      }
    }
  }

  assert_eq!(built, 13 * 3 * 4, "tree models built");
}

#[test]
fn a_tree_has_fewer_triangles_at_each_level_and_a_generous_near_one() {
  for (species, floor) in TREES {
    for variant in VARIANTS {
      let counts = Prop { species, variant }.lods(1.0).triangle_counts();

      assert!(
        counts.windows(2).all(|pair| pair[1] <= pair[0]),
        "{species:?} #{variant}: counts rise with distance: {counts:?}"
      );
      assert!(
        counts[0] >= floor,
        "{species:?} #{variant}: only {} triangles up close",
        counts[0]
      );
      assert!(
        counts[0] <= NEAR_MOST,
        "{species:?} #{variant}: {} triangles up close",
        counts[0]
      );
      assert!(
        counts[0] > counts[3],
        "{species:?} #{variant}: the horizon is no coarser: {counts:?}"
      );
      assert!(
        counts[3] < HORIZON_MOST,
        "{species:?} #{variant}: {} on the horizon",
        counts[3]
      );
    }
  }
}

#[test]
fn the_same_tree_is_the_same_mesh_every_time_and_two_individuals_differ() {
  for (species, _) in TREES {
    let detail = Detail::stock(Lod::Near);
    let first = Prop {
      species,
      variant: 0,
    }
    .model(detail);

    assert_eq!(
      first,
      Prop {
        species,
        variant: 0
      }
      .model(detail),
      "{species:?} is not repeatable"
    );
    assert_ne!(
      first,
      Prop {
        species,
        variant: 1
      }
      .model(detail),
      "{species:?}: two individuals match"
    );
  }
}

#[test]
fn every_tree_stands_as_tall_as_it_says_and_within_what_the_real_thing_reaches() {
  let mut measured = 0;

  for (species, _) in TREES {
    let size = species.size();

    for scale in [size.catalog_scale.0, size.catalog_scale.1] {
      let stands = size.reference_height * scale;

      assert!(
        stands >= size.real_range.0 && stands <= size.real_range.1,
        "{species:?} at scale {scale} stands {stands} m, outside {:?}",
        size.real_range
      );
    }

    for lod in Lod::ALL {
      let model = Prop {
        species,
        variant: 2,
      }
      .model(Detail::stock(lod));
      let top = model.bounds().expect("a tree has corners").max[1];

      assert!(
        (top - size.reference_height).abs() < HEIGHT_SLACK,
        "{species:?} at {lod:?} is {top} m tall, not {}",
        size.reference_height
      );
      measured += 1;
    }
  }

  assert_eq!(measured, 13 * 4, "heights measured");
}

#[test]
fn a_tree_that_blocks_the_way_says_where_its_trunk_is() {
  for (species, _) in TREES {
    let model = Prop {
      species,
      variant: 0,
    }
    .model(Detail::stock(Lod::Near));
    let solid = !matches!(
      species,
      PropSpecies::LogA | PropSpecies::ToadstoolA | PropSpecies::ToadstoolB
    );

    assert_eq!(
      model.colliders.len(),
      usize::from(solid),
      "{species:?} colliders"
    );
  }
}

#[test]
fn only_the_trees_and_deadwood_come_from_the_tree_builders() {
  let named: Vec<PropSpecies> = TREES.iter().map(|(species, _)| *species).collect();
  let sized = PropSpecies::ALL
    .into_iter()
    .filter(|species| named.contains(species))
    .filter(|species| species.size().real_range.1.is_finite())
    .count();

  assert_eq!(sized, 13, "tree species with a stated size");
}
