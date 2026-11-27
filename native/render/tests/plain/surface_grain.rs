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

  // Eleven materials, and the two floors under cover and brick, each painted as the
  // stone, wood or masonry it is drawn as.
  assert_eq!(painted, 14);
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
