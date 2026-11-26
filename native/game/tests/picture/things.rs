//! What stands on the land, as the picture shows it: a model drawn alone at each of its
//! levels, and its shadow on the ground beside it.

use game::Picture;

use crate::drawn::drawn;

/// A boulder alone on the meadow the phases were looked at on, at one level of detail.
fn boulder(level: &str) -> Option<Picture> {
  drawn(&[
    "--model",
    "prop/boulder_a",
    "--level",
    level,
    "--at",
    "221,137",
    "--hour",
    "12",
    "--size",
    "640x360",
  ])
}

/// How many pixels of the middle third of a picture are gray rock and not green meadow:
/// those whose green does not stand out over their red.
fn rock_pixels(picture: &Picture) -> u32 {
  let mut rock = 0;

  for down in picture.height / 3..picture.height * 2 / 3 {
    for across in picture.width / 3..picture.width * 2 / 3 {
      let [red, green, _blue] = picture.color_at(across, down).unwrap();

      rock += u32::from(u16::from(green) < u16::from(red) + 12);
    }
  }

  rock
}

#[test]
fn a_model_looked_at_alone_fills_the_middle_of_the_picture_at_every_level() {
  let mut counted = Vec::new();

  for level in ["0", "1", "2", "3"] {
    let Some(picture) = boulder(level) else {
      return;
    };

    counted.push(rock_pixels(&picture));
  }

  // The middle third is 213 by 120 pixels, and the camera holds the whole boulder with a
  // margin: the rock covers a good share of it at every level, and the coarsest level's
  // outline is within a third of the finest's.
  for (level, rock) in counted.iter().enumerate() {
    assert!(*rock > 4_000, "level {level}: only {rock} pixels of rock");
  }

  let (finest, coarsest) = (f64::from(counted[0]), f64::from(counted[3]));

  assert!((coarsest / finest - 1.0).abs() < 0.34, "{counted:?}");
}

#[test]
fn the_bare_ground_has_no_rock_where_the_boulder_stood() {
  // The same meadow from a free camera: grass, with nothing gray in the middle.
  let Some(picture) = drawn(&[
    "--bare", "--at", "221,137", "--height", "3", "--pitch", "-30", "--hour", "12", "--size",
    "640x360",
  ]) else {
    return;
  };

  assert!(
    rock_pixels(&picture) < 200,
    "{} pixels of rock",
    rock_pixels(&picture)
  );
}
