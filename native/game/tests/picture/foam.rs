//! The foam lies at the water's edge, wherever the tide and the swell have put that.

use game::Picture;

use crate::drawn::drawn;

/// A pixel is water when its blue stands this far above its red, 0–255: the sea is blue,
/// down to its palest shallows over the sand (22 and more), and the sand, the foam and the
/// grass are not (the foam's blue is under its red).
const WATER_BLUER_BY: i32 = 10;

/// A beach is this many rows of land under the water's edge, with no more water in them:
/// that leaves out the far shores, where the next inlet is a few rows down.
const BEACH_ROWS: usize = 80;

/// Foam is looked for in this many rows under the last row of water. The foam is whole at
/// the water's edge, so one row would do; four allow for the edge's own blend.
const EDGE_ROWS: usize = 4;

/// Sand has little blue in it and foam as much as it has red. A pixel is foam when its
/// blue is over one and a half times the sand's below it and 20 more: the 20 keeps the
/// grain of dim sand from counting.
const FOAM_BLUER_TIMES: f64 = 1.5;
/// See [`FOAM_BLUER_TIMES`].
const FOAM_BLUER_BY: f64 = 20.0;

/// The sand's blue is taken as the value a fifth of the way up the blues of the beach's
/// rows, sorted, so that foam lying wide on a flat does not pass for sand.
const SAND_RANK: usize = BEACH_ROWS / 5;

/// The least share of the beaches' edge that must have foam at it. Drawn at the tide's own
/// height, as it was, the foam stood meters up the sand and met the water along a seventh
/// of the edge at most (0.06 to 0.14 in the three pictures of phase 4); now it is 0.99 and
/// up at all three hours.
const LEAST_FOAMED_SHARE: f64 = 0.9;

/// The fewest pixels of water's edge the view must show for the share to mean anything.
const FEWEST_EDGE_PIXELS: usize = 1000;

/// Whether the pixel is water.
fn is_water([red, _green, blue]: [u8; 3]) -> bool {
  i32::from(blue) > i32::from(red) + WATER_BLUER_BY
}

/// How many pixels of the water's edge on a beach `picture` shows, and how many of them
/// have foam right under them.
fn foamed_edge(picture: &Picture) -> (usize, usize) {
  let (width, height) = (picture.width, picture.height);
  let at = |across: u32, down: usize| {
    picture
      .color_at(across, u32::try_from(down).unwrap())
      .unwrap()
  };
  let rows = usize::try_from(height).unwrap();
  let (mut edge, mut foamed) = (0, 0);

  for across in 0..width {
    // The sky and the far shore fill the top quarter of the picture.
    for down in rows / 4..rows - BEACH_ROWS - 2 {
      if !is_water(at(across, down)) || is_water(at(across, down + 1)) {
        continue;
      }

      let beach: Vec<[u8; 3]> = (down + 2..down + 2 + BEACH_ROWS)
        .map(|row| at(across, row))
        .collect();

      if beach.iter().copied().any(is_water) {
        continue;
      }

      let mut blues: Vec<u8> = beach.iter().map(|[_red, _green, blue]| *blue).collect();

      blues.sort_unstable();

      let sand = f64::from(blues[SAND_RANK]);
      let brightest = (down + 1..=down + EDGE_ROWS)
        .map(|row| at(across, row)[2])
        .max()
        .unwrap();

      edge += 1;
      foamed += usize::from(f64::from(brightest) > sand * FOAM_BLUER_TIMES + FOAM_BLUER_BY);
    }
  }

  (edge, foamed)
}

#[test]
fn the_foam_starts_where_the_water_meets_the_sand_at_high_water_and_at_low() {
  // A gentle beach of the world as it is since its sites were levelled (the map itself
  // changed with them, so the beach phase 4 was looked at on, 93.6,292.2, is another
  // shore now, with a steep bank to one side where the foam is under a pixel wide).
  for hour in ["13.5", "7.5", "12"] {
    let Some(picture) = drawn(&[
      "--at", "93,293", "--height", "4", "--yaw", "55", "--pitch", "-20", "--hour", hour,
      // The ground and the water alone: what stands on the beach would hide their meeting.
      "--bare",
    ]) else {
      return;
    };
    let (edge, foamed) = foamed_edge(&picture);

    assert!(
      edge >= FEWEST_EDGE_PIXELS,
      "hour {hour}: {edge} pixels of water's edge"
    );
    #[expect(
      clippy::cast_precision_loss,
      reason = "counts of pixels of one picture, far below what a double holds exactly"
    )]
    let share = foamed as f64 / edge as f64;

    assert!(
      share >= LEAST_FOAMED_SHARE,
      "hour {hour}: foam at {foamed} of {edge} pixels of the water's edge"
    );
  }
}
