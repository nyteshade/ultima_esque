//! Tests of the small props: shrubs, ferns, tufts, cacti, coral, kelp, rocks, haystacks.

use models::{ColliderShape, Detail, Lod, Model, Modelled, PROP_VARIANTS, Prop, PropSpecies};

use crate::support::assert_sound;

/// Every small prop, with the radius the game's collision takes it for at scale 1 (the
/// `GIRTH` table of `renderer/prop-colliders.js`), or `None` for one that is walked
/// through.
pub(crate) const GROUND: [(PropSpecies, Option<f64>); 17] = [
  (PropSpecies::FernA, None),
  (PropSpecies::CactusA, Some(0.3)),
  (PropSpecies::KelpA, None),
  (PropSpecies::CoralA, None),
  (PropSpecies::CoralB, None),
  (PropSpecies::ShrubA, None),
  (PropSpecies::ShrubB, None),
  (PropSpecies::RockA, None),
  (PropSpecies::RockB, None),
  (PropSpecies::BoulderA, Some(1.05)),
  (PropSpecies::EmberRockA, Some(0.6)),
  (PropSpecies::TuftA, None),
  (PropSpecies::TuftB, None),
  (PropSpecies::DryTuftA, None),
  (PropSpecies::ReedA, None),
  (PropSpecies::WheatA, None),
  (PropSpecies::HaystackA, Some(1.0)),
];

/// The grasses, which stand in thousands.
const GRASSES: [PropSpecies; 5] = [
  PropSpecies::TuftA,
  PropSpecies::TuftB,
  PropSpecies::DryTuftA,
  PropSpecies::ReedA,
  PropSpecies::WheatA,
];

/// The most triangles a grass may have up close, so a meadow of them can be drawn: the
/// second pass's budget for the props that stand in thousands (300 in the first pass,
/// when a tuft was a dozen blades).
const MOST_GRASS_TRIANGLES: usize = 1_500;

/// The most triangles a stand-in for the horizon may have.
const MOST_HORIZON_TRIANGLES: usize = 60;

/// How far a built prop's height may be from its reference height, as a share: the
/// tenth by which one individual differs from another, and a little for rounding.
const HEIGHT_TOLERANCE: f64 = 0.11;

/// One individual of a species at one level, at the stock quality.
pub(crate) fn built(species: PropSpecies, variant: u32, lod: Lod) -> Model {
  Prop { species, variant }.model(Detail::stock(lod))
}

#[test]
fn every_small_prop_at_every_level_is_a_sound_mesh_with_something_in_it() {
  let mut checked = 0;

  for (species, _) in GROUND {
    for variant in 0..PROP_VARIANTS {
      for lod in Lod::ALL {
        let model = built(species, variant, lod);
        let name = format!("{} #{variant} at {lod:?}", species.model_id());

        assert_sound(&name, &model);
        assert!(model.triangle_count() > 0, "{name} is empty");
        checked += 1;
      }
    }
  }

  assert_eq!(checked, 17 * 8 * 4, "models checked");
}

#[test]
fn a_small_prop_never_gains_triangles_with_distance_and_ends_as_a_few() {
  for (species, _) in GROUND {
    for variant in 0..PROP_VARIANTS {
      let counts = Lod::ALL.map(|lod| built(species, variant, lod).triangle_count());
      let name = species.model_id();

      assert!(
        counts.windows(2).all(|pair| pair[1] <= pair[0]),
        "{name} #{variant} gains triangles with distance: {counts:?}"
      );
      assert!(
        counts[3] < counts[0],
        "{name} #{variant} is no cheaper on the horizon: {counts:?}"
      );
      assert!(
        counts[3] <= MOST_HORIZON_TRIANGLES,
        "{name} #{variant} has {} triangles on the horizon",
        counts[3]
      );
    }
  }
}

#[test]
fn a_grass_is_cheap_enough_up_close_to_stand_in_thousands() {
  for species in GRASSES {
    for variant in 0..PROP_VARIANTS {
      let count = built(species, variant, Lod::Near).triangle_count();

      assert!(
        count <= MOST_GRASS_TRIANGLES,
        "{} #{variant} has {count} triangles",
        species.model_id()
      );
    }
  }
}

#[test]
fn the_same_prop_is_the_same_model_every_time_and_two_individuals_differ() {
  for (species, _) in GROUND {
    for lod in Lod::ALL {
      assert_eq!(
        built(species, 3, lod),
        built(species, 3, lod),
        "{} at {lod:?} is not the same twice",
        species.model_id()
      );
    }

    assert_ne!(
      built(species, 0, Lod::Near),
      built(species, 1, Lod::Near),
      "two individuals of {} are alike",
      species.model_id()
    );
  }
}

#[test]
fn every_small_prop_is_as_tall_as_its_size_says_and_as_the_real_thing_is() {
  for (species, _) in GROUND {
    let size = species.size();
    let name = species.model_id();
    let (smallest, largest) = (
      size.reference_height * size.catalog_scale.0,
      size.reference_height * size.catalog_scale.1,
    );

    assert!(
      smallest >= size.real_range.0 && largest <= size.real_range.1,
      "{name} stands {smallest}-{largest} m; the real thing {:?}",
      size.real_range
    );

    for variant in 0..PROP_VARIANTS {
      let top = built(species, variant, Lod::Near)
        .bounds()
        .expect("a prop has corners")
        .max[1];

      assert!(
        (top / size.reference_height - 1.0).abs() <= HEIGHT_TOLERANCE,
        "{name} #{variant} is {top} m tall, not about {}",
        size.reference_height
      );
    }
  }
}

#[test]
fn a_small_prop_keeps_its_height_at_every_level() {
  for (species, _) in GROUND {
    let near = built(species, 2, Lod::Near).bounds().expect("corners").max[1];

    for lod in Lod::ALL {
      let top = built(species, 2, lod).bounds().expect("corners").max[1];

      assert!(
        (top / near - 1.0).abs() < 0.02,
        "{} is {top} m at {lod:?} and {near} m up close",
        species.model_id()
      );
    }
  }
}

#[test]
fn a_solid_small_prop_carries_the_circle_the_games_collision_takes_it_for() {
  for (species, girth) in GROUND {
    for lod in Lod::ALL {
      let model = built(species, 0, lod);
      let radii: Vec<f64> = model
        .colliders
        .iter()
        .map(|collider| match collider.shape {
          ColliderShape::Round { radius } => radius,
          ColliderShape::Rect { .. } => panic!("{} has a square collider", species.model_id()),
        })
        .collect();

      assert_eq!(
        radii,
        girth.into_iter().collect::<Vec<f64>>(),
        "{} at {lod:?}",
        species.model_id()
      );
    }
  }
}

#[test]
fn a_solid_small_prop_is_no_narrower_than_its_collision_circle() {
  for (species, girth) in GROUND {
    let Some(girth) = girth else {
      continue;
    };
    let bounds = built(species, 0, Lod::Near).bounds().expect("corners");
    // The cactus's arms reach out past its trunk; what must cover the circle is the
    // trunk, so only the narrowest of the four sides is held to it, with a little slack
    // for the grooves between ribs.
    let narrowest = [-bounds.min[0], bounds.max[0], -bounds.min[2], bounds.max[2]]
      .into_iter()
      .fold(f64::INFINITY, f64::min);

    assert!(
      narrowest >= girth * 0.9,
      "{} reaches only {narrowest} m from its middle; its collision circle is {girth} m",
      species.model_id()
    );
  }
}

#[test]
fn a_blade_of_grass_is_held_at_its_root_and_free_at_its_tip() {
  for species in GRASSES {
    let model = built(species, 0, Lod::Near);
    let top = model.bounds().expect("corners").max[1];
    let (mut rooted, mut free) = (f32::INFINITY, 0.0_f32);

    for vertex in &model.sheets.vertices {
      if f64::from(vertex.position[1]) < top * 0.05 {
        rooted = rooted.min(vertex.wind);
      }

      free = free.max(vertex.wind);
    }

    assert!(
      rooted < 0.01,
      "{} moves {rooted} at its root",
      species.model_id()
    );
    assert!(
      free > 0.95,
      "{} moves only {free} at its tip",
      species.model_id()
    );
  }
}
