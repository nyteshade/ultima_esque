//! Dungeon levels: sound meshes that can be walked from the way in.

use models::{Detail, DungeonKind, DungeonLevel, Lod, Modelled};

use crate::building_plans::SEEDS;
use crate::support::assert_sound;

#[test]
fn whoever_climbs_down_into_a_dungeon_can_walk_to_most_of_the_level_and_to_the_way_down() {
  let mut levels = 0;

  for kind in DungeonKind::ALL {
    for seed in SEEDS {
      for level in 1..=3 {
        let made = DungeonLevel::new(kind, seed, level);
        let (share, down) = made.reach();

        assert!(
          !made.blocked(made.way_in.0, made.way_in.1),
          "{} {seed} level {level}: something solid where the walker appears",
          kind.name()
        );
        assert!(
          share > 0.9,
          "{} {seed} level {level}: only {share:.3} can be walked to",
          kind.name()
        );
        assert!(
          down,
          "{} {seed} level {level}: the way down cannot be reached",
          kind.name()
        );
        assert_eq!(
          made,
          DungeonLevel::new(kind, seed, level),
          "the same seed and level"
        );
        levels += 1;
      }
    }
  }

  assert_eq!(levels, 2 * 7 * 3, "levels walked");
}

#[test]
fn a_dungeon_level_is_a_sound_mesh_at_every_level_of_detail() {
  for kind in DungeonKind::ALL {
    for level in [1, 3] {
      let made = DungeonLevel::new(kind, 733, level);
      let chain = made.lods(1.0);
      let counts = chain.triangle_counts();

      for lod in Lod::ALL {
        assert_sound(
          &format!("{} level {level} at {lod:?}", kind.name()),
          chain.level(lod),
        );
      }

      assert!(
        counts.windows(2).all(|pair| pair[0] >= pair[1]) && counts[0] > counts[3],
        "{counts:?}"
      );
      // The roof is 4.4 m up and the level 108 m across.
      let bounds = made
        .model(Detail::stock(Lod::Near))
        .bounds()
        .expect("a level has corners");

      assert!(
        (bounds.max[1] - 4.4).abs() < 0.6 && (bounds.max[0] - bounds.min[0] - 108.0).abs() < 1.0
      );
    }
  }
}
