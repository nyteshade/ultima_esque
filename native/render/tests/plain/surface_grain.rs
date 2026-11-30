//! The grain of each surface a model can have.

use models::Surface;
use render::{
  GRAIN_CHANNELS, GRAIN_FLAT_SLOPE, GRAIN_TEXELS, grain_picture, grain_pixel, grain_span, has_grain,
};

#[test]
fn every_surface_with_a_grain_has_a_picture_that_varies_and_stays_light() {
  let mut painted = 0;

  for surface in Surface::ALL {
    let picture = grain_picture(surface);
    let grays: Vec<u8> = picture.iter().step_by(GRAIN_CHANNELS).copied().collect();

    assert_eq!(
      picture.len(),
      (GRAIN_TEXELS * GRAIN_TEXELS) as usize * GRAIN_CHANNELS
    );

    let (least, most) = (*grays.iter().min().unwrap(), *grays.iter().max().unwrap());
    let mean =
      grays.iter().map(|gray| f64::from(*gray)).sum::<f64>() / f64::from(GRAIN_TEXELS).powi(2);

    if has_grain(surface) {
      // It has something to show, and leaves its surface more than half its own colour
      // overall (bark, the darkest, 0.59 by the browser version's own pattern): the colour
      // is the model's, the grain only breaks it up.
      assert!(most - least > 20, "{surface:?} is flat: {least} to {most}");
      assert!(mean > 255.0 * 0.55, "{surface:?} is dark: {mean}");
      painted += 1;
    } else {
      assert!(
        least == 255 && most == 255,
        "{surface:?} has no grain yet is not white"
      );
    }
  }

  // Eleven materials, and the two floors under cover, brick and planking, each painted as
  // the stone, planks or masonry it is drawn as.
  assert_eq!(painted, 15);
}

#[test]
fn a_surface_with_no_grain_has_no_slope_and_reads_back_as_exactly_flat() {
  let picture = grain_picture(Surface::Plain);

  for texel in picture.as_chunks::<GRAIN_CHANNELS>().0 {
    // The byte that stands for no slope, which the shader takes away again.
    assert_eq!((texel[1], texel[2]), (128, 128));
  }

  assert_eq!((128.0_f64 / 255.0).to_bits(), GRAIN_FLAT_SLOPE.to_bits());
}

#[test]
fn masonry_is_coursed_up_the_wall_with_darker_joints_and_blocks_half_a_meter_long() {
  let [across, up] = grain_span(Surface::Masonry);

  // Eight courses and four blocks to a repeat of two meters: 25 cm by 50 cm.
  assert_eq!((across / 4.0, up / 8.0), (0.5, 0.25));

  // Just above the foot of a course lies its bed joint, all the way across; halfway up
  // the course is the block's face, lighter, broken only by the joints between blocks.
  let joint: Vec<u8> = (0..64)
    .map(|step| grain_pixel(Surface::Masonry, f64::from(step) / 64.0, 0.004))
    .collect();
  let face: Vec<u8> = (0..64)
    .map(|step| grain_pixel(Surface::Masonry, f64::from(step) / 64.0, 0.06))
    .collect();
  let mean = |row: &[u8]| row.iter().map(|gray| f64::from(*gray)).sum::<f64>() / 64.0;

  assert!(
    mean(&joint) < mean(&face) * 0.75,
    "{} against {}",
    mean(&joint),
    mean(&face)
  );
}

#[test]
fn the_slope_stored_beside_a_gray_is_the_change_of_gray_across_it() {
  let picture = grain_picture(Surface::Wood);
  let side = GRAIN_TEXELS as usize;
  let gray =
    |x: usize, y: usize| f64::from(picture[((y % side) * side + x % side) * GRAIN_CHANNELS]);
  let mut checked = 0;

  for (x, y) in [(10, 10), (100, 37), (0, 200), (255, 255), (64, 0)] {
    let stored = f64::from(picture[(y * side + x) * GRAIN_CHANNELS + 1]);
    // Half the difference of the texels either side, wrapping; twice it of the byte's range.
    let slope = (gray(x + 1, y) - gray(x + side - 1, y)) / 2.0 / 255.0;
    let expected = (128.0 + slope * 2.0 * 255.0).round().clamp(0.0, 255.0);

    assert!(
      (stored - expected).abs() <= 1.0,
      "at {x},{y}: {stored} for {expected}"
    );
    checked += 1;
  }

  assert_eq!(checked, 5);
}

/// Each wood texel of the 256 by 256 picture, row by row.
fn wood_picture() -> Vec<u8> {
  let side = f64::from(GRAIN_TEXELS);

  (0..GRAIN_TEXELS)
    .flat_map(|row| {
      (0..GRAIN_TEXELS).map(move |column| {
        grain_pixel(
          Surface::Wood,
          f64::from(column) / side,
          f64::from(row) / side,
        )
      })
    })
    .collect()
}

#[test]
fn wood_is_painted_texel_for_texel_as_the_browser_paints_it() {
  // Figures from model-atlas.js's own `wood` and `woodKnot`, run in Node over the same
  // 256 by 256 texels: the sum of the grays, the sum weighted by (7x + 13y) mod 101, the
  // texels darker than 120 (the knots' hearts: a piece of wood has no seams), and seven
  // texels by name.
  let picture = wood_picture();
  let side = GRAIN_TEXELS as usize;
  let sum: u64 = picture.iter().map(|gray| u64::from(*gray)).sum();
  let weighted: u64 = picture
    .iter()
    .enumerate()
    .map(|(index, gray)| {
      u64::from(*gray) * (((index % side) * 7 + (index / side) * 13) % 101) as u64
    })
    .sum();
  let dark = picture.iter().filter(|gray| **gray < 120).count();
  let picks: Vec<u8> = [
    (10, 20),
    (100, 37),
    (200, 140),
    (33, 250),
    (129, 64),
    (64, 192),
    (250, 5),
  ]
  .iter()
  .map(|(x, y)| picture[y * side + x])
  .collect();

  assert_eq!((sum, weighted, dark), (13_356_474, 667_817_345, 217));
  assert_eq!(picks, [230, 203, 205, 203, 219, 219, 211]);
}

/// A count of texels as a number to measure with.
fn texels(count: usize) -> f64 {
  f64::from(u32::try_from(count).expect("a picture is 256 texels a side"))
}

#[test]
fn a_knot_is_small_lies_inside_one_plank_and_is_drawn_out_along_the_grain() {
  // The knots' hearts are the only texels darker than 120 away from the seams between
  // planks. Gathered into touching groups, each is one knot.
  let picture = wood_picture();
  let side = GRAIN_TEXELS as usize;
  let plank = side / 4;
  let [meters_across, meters_along] = grain_span(Surface::Wood);
  let texel = [meters_across, meters_along].map(|meters| meters / f64::from(GRAIN_TEXELS));
  let mut seen = vec![false; picture.len()];
  let mut knots = 0;

  for start in 0..picture.len() {
    if seen[start] || picture[start] >= 120 || (start % side) % plank < plank / 20 {
      continue;
    }

    // The group's texels, found by flood, and its extent in texels.
    let mut todo = vec![start];
    let (mut least_x, mut most_x, mut least_y, mut most_y) = (side, 0, side, 0);

    seen[start] = true;

    while let Some(at) = todo.pop() {
      let (x, y) = (at % side, at / side);

      (least_x, most_x, least_y, most_y) =
        (least_x.min(x), most_x.max(x), least_y.min(y), most_y.max(y));

      for (dx, dy) in [(1, 0), (side - 1, 0), (0, 1), (0, side - 1)] {
        let next = (y + dy) % side * side + (x + dx) % side;

        if !seen[next] && picture[next] < 120 && (next % side) % plank >= plank / 20 {
          seen[next] = true;
          todo.push(next);
        }
      }
    }

    let width = texels(most_x - least_x + 1) * texel[0];
    let length = texels(most_y - least_y + 1) * texel[1];

    // Inside one plank, a few centimeters across, and longer along than across.
    assert_eq!(least_x / plank, most_x / plank, "a knot crosses a seam");
    assert!(width < 0.05, "a knot {width} m wide");
    assert!(length > width, "a knot {length} m long and {width} m wide");
    knots += 1;
  }

  // About one every 90 cm of plank: sixteen stretches of 40 cm in a repeat.
  assert!((3..=12).contains(&knots), "{knots} knots in a repeat");
}
