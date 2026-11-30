//! The ground's grain: the three painters `rules::textures` does not hold, and how large
//! each grain is laid on a map.

use render::{
  DETAIL_MAP_CHANNELS, DETAIL_MAP_TEXELS, GrainSpans, ROCK_GRAIN_TEXELS, SAND_GRAIN_TEXELS,
  SLOPE_GAIN, SLOPE_ZERO, SOIL_GRAIN_TEXELS, detail_map, rock_grain_pixel, sand_grain_pixel,
  slope_byte, soil_grain_pixel,
};
use rules::textures::{ground_detail_pixel, painted};

/// The darkest, the mean and the lightest gray of a painted texture, each as a share of
/// full brightness, and how many texels it has.
fn grays(texels: u32, pixel: fn(f64, f64) -> u8) -> (f64, f64, f64, usize) {
  let bytes = painted(texels, |u, v| [pixel(u, v)]);
  let share = |byte: u8| f64::from(byte) / 255.0;
  let darkest = bytes.iter().copied().min().unwrap();
  let lightest = bytes.iter().copied().max().unwrap();
  let total: f64 = bytes.iter().copied().map(share).sum();

  (
    share(darkest),
    total / f64::from(texels * texels),
    share(lightest),
    bytes.len(),
  )
}

#[test]
fn the_rock_is_gray_stone_between_about_half_and_full_brightness() {
  let (darkest, mean, lightest, count) = grays(ROCK_GRAIN_TEXELS, rock_grain_pixel);

  // noise-textures.js says "between about 0.55 and 1"; a crack on a ledge is darker.
  assert_eq!(count, 256 * 256);
  assert!(darkest > 0.3 && darkest < 0.6, "darkest {darkest}");
  assert!(mean > 0.7 && mean < 0.8, "mean {mean}");
  assert!(lightest > 0.95, "lightest {lightest}");
}

#[test]
fn the_sand_is_light_between_about_four_fifths_and_full_brightness() {
  let (darkest, mean, lightest, count) = grays(SAND_GRAIN_TEXELS, sand_grain_pixel);

  assert_eq!(count, 256 * 256);
  assert!(darkest > 0.78 && darkest < 0.86, "darkest {darkest}");
  assert!(mean > 0.88 && mean < 0.92, "mean {mean}");
  assert!(lightest > 0.95, "lightest {lightest}");
}

#[test]
fn the_soil_is_darker_than_the_sand_and_has_litter_on_it() {
  let (darkest, mean, lightest, count) = grays(SOIL_GRAIN_TEXELS, soil_grain_pixel);
  let (_, sand_mean, _, _) = grays(SAND_GRAIN_TEXELS, sand_grain_pixel);

  assert_eq!(count, 256 * 256);
  assert!(darkest > 0.5 && darkest < 0.7, "darkest {darkest}");
  assert!(mean > 0.78 && mean < 0.86, "mean {mean}");
  assert!(mean < sand_mean);
  assert!(lightest > 0.9, "lightest {lightest}");
}

/// What Node gives for a painter of noise-textures.js, copied out of its closure and run
/// over the whole texture: the sum of every texel's gray, a sum weighted by where each
/// texel is (each gray times one more than its position modulo 251, the total modulo
/// 1,000,000,007), which a texel out of place changes, and seven texels by column and row.
struct FromNode {
  sum: u64,
  weighted: u64,
  picks: [u8; 7],
}

/// The columns and rows of the seven texels of [`FromNode::picks`].
const PICKED: [(u32, u32); 7] = [
  (0, 0),
  (1, 0),
  (0, 1),
  (17, 200),
  (255, 255),
  (128, 64),
  (200, 31),
];

/// Holds a painter to what Node gave for its JavaScript. The rock and the sand go through
/// `Math.sin`, which V8 and Rust do not promise to agree on to the last bit: if another
/// platform's math library moves a texel that falls on a half, compare each texel to within
/// one step instead (guideline rule 24).
fn assert_painted_as_node_paints(texels: u32, pixel: fn(f64, f64) -> u8, node: &FromNode) {
  let bytes = painted(texels, |u, v| [pixel(u, v)]);
  let sum: u64 = bytes.iter().copied().map(u64::from).sum();
  let weighted = (0_u64..).zip(&bytes).fold(0, |total, (position, gray)| {
    (total + u64::from(*gray) * (1 + position % 251)) % 1_000_000_007
  });
  let size = f64::from(texels);
  let picks = PICKED.map(|(column, row)| pixel(f64::from(column) / size, f64::from(row) / size));

  assert_eq!(bytes.len(), 256 * 256);
  assert_eq!(picks, node.picks);
  assert_eq!(sum, node.sum);
  assert_eq!(weighted, node.weighted);
}

#[test]
fn the_rock_is_painted_as_the_javascript_paints_it() {
  assert_painted_as_node_paints(
    ROCK_GRAIN_TEXELS,
    rock_grain_pixel,
    &FromNode {
      sum: 12_411_361,
      weighted: 572_469_876,
      picks: [212, 206, 201, 229, 218, 201, 159],
    },
  );
}

#[test]
fn the_sand_is_painted_as_the_javascript_paints_it() {
  assert_painted_as_node_paints(
    SAND_GRAIN_TEXELS,
    sand_grain_pixel,
    &FromNode {
      sum: 15_044_629,
      weighted: 894_365_217,
      picks: [226, 223, 224, 212, 228, 212, 215],
    },
  );
}

#[test]
fn the_soil_is_painted_as_the_javascript_paints_it() {
  assert_painted_as_node_paints(
    SOIL_GRAIN_TEXELS,
    soil_grain_pixel,
    &FromNode {
      sum: 13_439_992,
      weighted: 690_430_508,
      picks: [228, 228, 229, 179, 227, 231, 229],
    },
  );
}

/// The mean step of gray between neighbouring texels of a painted texture: across inside
/// it, across its wrap (the last column to the first), down inside it and down its wrap.
fn steps_of_gray(texels: u32, pixel: fn(f64, f64) -> u8) -> [f64; 4] {
  let bytes = painted(texels, |u, v| [pixel(u, v)]);
  let side = texels as usize;
  let gray = |column: usize, row: usize| i32::from(bytes[row * side + column]);
  let mut sums = [0_i32; 4];

  for row in 0..side {
    for column in 0..side {
      let across = (gray(column, row) - gray((column + 1) % side, row)).abs();
      let down = (gray(column, row) - gray(column, (row + 1) % side)).abs();

      sums[usize::from(column == side - 1)] += across;
      sums[2 + usize::from(row == side - 1)] += down;
    }
  }

  let inside = f64::from(texels * (texels - 1));
  let wrap = f64::from(texels);

  [
    f64::from(sums[0]) / inside,
    f64::from(sums[1]) / wrap,
    f64::from(sums[2]) / inside,
    f64::from(sums[3]) / wrap,
  ]
}

#[test]
fn each_grain_meets_itself_across_its_wrap_with_no_line() {
  // Before the strata leaned a third and the ripples two sevenths, the rock stepped 29.35
  // across its wrap against 4.32 inside, and the sand 9.10 down it against 2.07: a line
  // every 12.8 m on a cliff and every 6.4 m on a beach.
  for (name, texels, pixel) in [
    (
      "rock",
      ROCK_GRAIN_TEXELS,
      rock_grain_pixel as fn(f64, f64) -> u8,
    ),
    ("sand", SAND_GRAIN_TEXELS, sand_grain_pixel),
    ("soil", SOIL_GRAIN_TEXELS, soil_grain_pixel),
  ] {
    let [across, across_wrap, down, down_wrap] = steps_of_gray(texels, pixel);

    assert!(
      across_wrap <= across,
      "{name}: {across_wrap} across the wrap, {across} inside"
    );
    assert!(
      down_wrap <= down,
      "{name}: {down_wrap} down the wrap, {down} inside"
    );
  }
}

#[test]
fn the_grains_fit_meridian_as_the_browser_lays_them() {
  let spans = GrainSpans::on((5120.0, 5120.0));

  assert_eq!(spans.detail, [6.4, 6.4]);
  assert_eq!(spans.rock, [12.8, 12.8, 12.8]);
}

#[test]
fn the_grains_repeat_a_whole_number_of_times_across_a_map_of_any_size() {
  for map in [(5000.0, 3000.0), (640.0, 1000.0), (5.0, 9.0)] {
    let spans = GrainSpans::on(map);

    for (span, meters) in [
      (spans.detail[0], map.0),
      (spans.detail[1], map.1),
      (spans.rock[0], map.0),
      (spans.rock[2], map.1),
    ] {
      let repeats = meters / span;

      assert!(repeats >= 1.0);
      assert!(
        (repeats - repeats.round()).abs() < 1e-9,
        "{repeats} repeats"
      );
    }

    // Height does not wrap.
    assert_eq!(spans.rock[1], 12.8);
  }
}

/// The four bytes of the detail map's texel at a column and a row.
fn detail_texel(map: &[u8], column: u32, row: u32) -> [u8; 4] {
  let at = (row * DETAIL_MAP_TEXELS + column) as usize * DETAIL_MAP_CHANNELS;

  [map[at], map[at + 1], map[at + 2], map[at + 3]]
}

#[test]
fn the_detail_map_holds_the_grasss_grain_and_the_sands_texel_for_texel() {
  let map = detail_map();
  let side = DETAIL_MAP_TEXELS as usize;
  let size = f64::from(DETAIL_MAP_TEXELS);

  assert_eq!(map.len(), side * side * DETAIL_MAP_CHANNELS);

  for (column, row) in [(0, 0), (1, 0), (17, 200), (255, 255), (128, 64)] {
    let (u, v) = (f64::from(column) / size, f64::from(row) / size);
    let [grain, _, _, sand] = detail_texel(&map, column, row);

    assert_eq!(grain, ground_detail_pixel(u, v));
    assert_eq!(sand, sand_grain_pixel(u, v));
  }
}

#[test]
fn a_slope_is_half_the_difference_of_the_texels_either_side_taken_round_the_edge() {
  let map = detail_map();
  let last = DETAIL_MAP_TEXELS - 1;
  let grain = |column, row| detail_texel(&map, column, row)[0];

  for (column, row) in [(5, 9), (100, 31), (200, 254)] {
    let [_, across, down, _] = detail_texel(&map, column, row);

    assert_eq!(
      across,
      slope_byte(grain(column - 1, row), grain(column + 1, row))
    );
    assert_eq!(
      down,
      slope_byte(grain(column, row - 1), grain(column, row + 1))
    );
  }

  // The first column's neighbour before it is the last column, and so with the rows.
  let [_, across, down, _] = detail_texel(&map, 0, 0);

  assert_eq!(across, slope_byte(grain(last, 0), grain(1, 0)));
  assert_eq!(down, slope_byte(grain(0, last), grain(0, 1)));
}

#[test]
fn a_slope_byte_stands_for_gain_times_the_slope_from_the_middle_of_its_range() {
  assert_eq!(slope_byte(200, 200), SLOPE_ZERO);
  // Two steps of gray lighter over two texels is one a texel.
  assert_eq!(
    f64::from(slope_byte(200, 202)),
    f64::from(SLOPE_ZERO) + SLOPE_GAIN
  );
  assert_eq!(
    f64::from(slope_byte(202, 200)),
    f64::from(SLOPE_ZERO) - SLOPE_GAIN
  );
  // Too steep for a byte stops at its end.
  assert_eq!(slope_byte(0, 255), 255);
  assert_eq!(slope_byte(255, 0), 0);
}

#[test]
fn the_steepest_slope_fits_its_byte() {
  let map = detail_map();
  let mut steepest = 0.0_f64;
  let mut texels = 0;

  for [_, across, down, _] in map.as_chunks::<DETAIL_MAP_CHANNELS>().0 {
    for stored in [*across, *down] {
      // A slope stopped at a byte's end would have lost its size.
      assert!(stored > 0 && stored < 255);
      steepest = steepest.max((f64::from(stored) - f64::from(SLOPE_ZERO)).abs() / SLOPE_GAIN);
    }

    texels += 1;
  }

  assert_eq!(texels, (DETAIL_MAP_TEXELS * DETAIL_MAP_TEXELS) as usize);
  // The figure SLOPE_GAIN's derivation quotes, in steps of gray a texel.
  assert_eq!(steepest, 3.0);
}
