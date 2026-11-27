//! Tests of the seven-rung ladder of levels of detail.

use models::{Lod, named_ladder, named_lods};

/// One model of each family, to build ladders of.
const SAMPLES: [&str; 6] = [
  "prop/broadleaf_a",
  "prop/shrub_a",
  "furniture/barrel",
  "yard/well",
  "landmark/shrine",
  "building/cottage",
];

/// Where each rung begins, in metres: each twice as far as the one before, the four
/// levels' own 0, 30, 120 and 480 among them.
const RUNG_FROM: [f64; 7] = [0.0, 15.0, 30.0, 60.0, 120.0, 240.0, 480.0];

#[test]
fn a_ladder_has_seven_rungs_with_the_four_levels_among_them() {
  for name in SAMPLES {
    let ladder = named_ladder(name, 1.0).expect("a catalog name builds");
    let chain = named_lods(name, 1.0).expect("a catalog name builds");
    let from: Vec<f64> = ladder.rungs.iter().map(|rung| rung.from_metres).collect();

    assert_eq!(from, RUNG_FROM, "{name}: where the rungs begin");

    for lod in Lod::ALL {
      assert_eq!(
        &ladder.rungs[lod.rank() * 2].model,
        chain.level(lod),
        "{name}: rung {} is not the {lod:?} level",
        lod.rank() * 2
      );
    }
  }
}

#[test]
fn a_ladder_never_has_more_triangles_on_a_farther_rung() {
  for name in SAMPLES {
    let counts = named_ladder(name, 1.0)
      .expect("a catalog name builds")
      .triangle_counts();

    assert!(
      counts.windows(2).all(|pair| pair[1] <= pair[0]),
      "{name}: triangles rise with distance: {counts:?}"
    );
    println!("{name}: {counts:?}");
  }
}
