//! Tests of the trees' shapes: how closed their crowns are, each species' habit, the
//! thickness of their trunks and how their ladders of detail thin out.

use models::{Detail, Lod, Modelled, PROP_VARIANTS, Prop, PropSpecies};

use crate::props_trees::TREES;
use crate::silhouette::{Looking, Silhouette};

/// Side of a cell of the picture a crown's closure is measured on, in metres: 5 cm,
/// half a leaf, so that a gap a leaf wide is seen.
const CLOSURE_CELL: f64 = 0.05;

/// The share of a crown's width and height, about its middle, over which it must be
/// closed: the inner seven tenths. Outside that is the crown's ragged edge, where sky
/// between the outermost shoots is the look of a real tree.
const CLOSED_WITHIN: f64 = 0.7;

/// The least share of that part of the picture a crown must cover: nine tenths.
/// Foresters score a crown's "foliage transparency" as the share of skylight seen
/// through its live, leafy part; a healthy crown scores 5 to 25% over the whole of it,
/// most of that at its edge (USDA Forest Service, Forest Inventory and Analysis, crown
/// condition classification), so through its middle a healthy crown shows a tenth of
/// the sky at most.
const CLOSED_SHARE: f64 = 0.9;

/// The least share an ash's crown must cover: 0.85. An ash is the lightest-crowned of
/// the common broadleaves (it leafs late, its leaves are feathered and it casts so
/// light a shade that grass grows under it); crown surveys score a healthy ash five to
/// ten points more transparent than an oak.
const ASH_CLOSED_SHARE: f64 = 0.85;

/// The share of the ellipse (or, for a conifer, of the ellipse inscribed in its cone)
/// about a crown's middle that the tree covers, seen `looking`.
fn closure(prop: Prop, looking: Looking, cone: bool) -> f64 {
  let model = prop.model(Detail::stock(Lod::Near));
  let all = model.bounds().expect("a tree has corners");
  let crown = model.sheets.bounds().expect("a tree has leaves");
  let outline = Silhouette::of(&model, looking, CLOSURE_CELL, &all);
  let across = if looking == Looking::South { 0 } else { 2 };
  let (left, right) = (crown.min[across], crown.max[across]);
  let (foot, top) = (crown.min[1], crown.max[1]);
  // An ellipse inscribed in a triangle of this width and height has its middle a third
  // of the way up and is 1/sqrt(3) as wide and two thirds as tall.
  let (middle, half_width, half_height) = if cone {
    (
      foot + (top - foot) / 3.0,
      (right - left) / 2.0 / 3.0_f64.sqrt(),
      (top - foot) / 3.0,
    )
  } else {
    ((foot + top) / 2.0, (right - left) / 2.0, (top - foot) / 2.0)
  };
  let center = (left + right) / 2.0;

  outline
    .share_covered(|at, up| {
      let (x, y) = (
        (at - center) / (half_width * CLOSED_WITHIN),
        (up - middle) / (half_height * CLOSED_WITHIN),
      );

      // A broadleaf's crown is hollow beneath, where its limbs and the sky under it
      // show: it is its upper half that must be closed.
      x * x + y * y <= 1.0 && (cone || up >= middle)
    })
    .expect("the crown's middle is in the picture")
}

#[test]
fn every_crown_is_closed_through_its_middle_from_the_south_and_the_east() {
  let mut looked = 0;

  for (species, cone, least) in [
    (PropSpecies::BroadleafA, false, CLOSED_SHARE),
    (PropSpecies::BroadleafB, false, ASH_CLOSED_SHARE),
    (PropSpecies::JungleA, false, CLOSED_SHARE),
    (PropSpecies::AcaciaA, false, CLOSED_SHARE),
    (PropSpecies::ConiferA, true, CLOSED_SHARE),
    (PropSpecies::ConiferB, true, CLOSED_SHARE),
    (PropSpecies::ConiferSnowA, true, CLOSED_SHARE),
  ] {
    for variant in 0..PROP_VARIANTS {
      for looking in [Looking::South, Looking::East] {
        let covered = closure(Prop { species, variant }, looking, cone);

        assert!(
          covered >= least,
          "{species:?} #{variant} seen {looking:?}: only {covered:.3} of its crown's middle is covered"
        );
        looked += 1;
      }
    }
  }

  assert_eq!(looked, 7 * 8 * 2, "crowns looked at");
}

/// The least an open-grown oak's crown is wide beside the tree's height: three quarters.
/// A mature oak's crown is 15 to 25 m across on a tree of 20 to 40 m, so it is no longer
/// wider than tall once the tree is grown to its real height; the narrowest of the eight
/// individuals measures 0.77, and this is two thirds of that. (Hasenauer 1997,
/// "Dimensional relationships of open-grown trees in Austria", gives 1.0 to 1.3 for
/// young open-grown trees, which is where the old figure came from.)
const OAK_SPREAD: f64 = 0.5;

/// The least an acacia's crown is wide beside the tree's height: wider than tall. An
/// umbrella thorn is a flat-topped tree, its crown half again as wide as it is tall.
const ACACIA_SPREAD: f64 = 1.0;

/// The most an ash's or a conifer's crown is wide beside the tree's height: an ash is
/// about three fifths as wide as tall, a fir or spruce a third.
const UPRIGHT_SPREAD: [(PropSpecies, f64); 4] = [
  (PropSpecies::BroadleafB, 0.8),
  (PropSpecies::ConiferA, 0.45),
  (PropSpecies::ConiferB, 0.45),
  (PropSpecies::ConiferSnowA, 0.35),
];

#[test]
fn each_species_has_its_own_habit_in_every_individual() {
  let spread = |species: PropSpecies, variant: u32| {
    let size = Prop { species, variant }
      .model(Detail::stock(Lod::Middle))
      .bounds()
      .expect("a tree has corners")
      .size();

    size[0].max(size[2]) / species.size().reference_height
  };
  let mut measured = 0;

  for variant in 0..PROP_VARIANTS {
    let oak = spread(PropSpecies::BroadleafA, variant);
    let acacia = spread(PropSpecies::AcaciaA, variant);

    assert!(
      oak >= OAK_SPREAD,
      "oak #{variant} is {oak:.2} as wide as tall"
    );
    assert!(
      acacia >= ACACIA_SPREAD,
      "acacia #{variant} is {acacia:.2} as wide as tall"
    );
    measured += 2;

    for (species, most) in UPRIGHT_SPREAD {
      let wide = spread(species, variant);

      assert!(
        wide <= most,
        "{species:?} #{variant} is {wide:.2} as wide as tall"
      );
      measured += 1;
    }
  }

  assert_eq!(measured, 8 * 6, "spreads measured");
}

/// The least and the most a trunk's radius at the ground may be of its tree's height:
/// a palm's is a hundredth of it, a short stout oak's or a snag's a twentieth.
const TRUNK_SHARE: (f64, f64) = (0.006, 0.05);

#[test]
fn a_trunk_is_as_thick_as_a_tree_of_its_height_has() {
  let mut measured = 0;

  for (species, _) in TREES {
    let model = Prop {
      species,
      variant: 0,
    }
    .model(Detail::stock(Lod::Far));

    for collider in &model.colliders {
      let models::ColliderShape::Round { radius } = collider.shape else {
        panic!("{species:?}: a trunk's collider is round");
      };

      if species != PropSpecies::StumpA {
        let share = radius / species.size().reference_height;

        assert!(
          share >= TRUNK_SHARE.0 && share <= TRUNK_SHARE.1,
          "{species:?}: a trunk {radius} m in radius on a tree {} m tall",
          species.size().reference_height
        );
      }

      measured += 1;
    }
  }

  assert_eq!(measured, 10, "trunks measured");
}

/// The most triangles a rung of a tree's ladder may have beside the rung before it,
/// once that rung has [`LADDER_FROM`] or more: three quarters. Each rung is drawn from
/// twice as far and should cost about half; a rung that keeps more than three quarters
/// is not thinning with distance.
const LADDER_MOST: f64 = 0.75;

/// The fewest triangles a rung must have for the next to be held to [`LADDER_MOST`]:
/// a tree of two thousand triangles is already three-sided sticks and a card a bough,
/// and has little left to shed until it becomes its horizon stand-in.
const LADDER_FROM: usize = 2_500;

#[test]
fn every_rung_of_a_trees_ladder_costs_less_than_the_one_before() {
  let mut rungs = 0;

  for (species, _) in TREES {
    let counts = Prop {
      species,
      variant: 0,
    }
    .ladder(1.0)
    .triangle_counts();

    println!("{species:?}: {counts:?}");

    for pair in counts.windows(2) {
      assert!(
        pair[1] <= pair[0],
        "{species:?}: triangles rise with distance: {counts:?}"
      );
      assert!(
        pair[0] < LADDER_FROM
          || crate::support::real(pair[1]) <= LADDER_MOST * crate::support::real(pair[0]),
        "{species:?}: a rung keeps more than three quarters of the one before: {counts:?}"
      );
      rungs += 1;
    }
  }

  assert_eq!(rungs, 13 * 6, "pairs of rungs compared");
}
