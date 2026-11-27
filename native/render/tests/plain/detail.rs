//! Levels of detail chosen from size on screen.

use render::{DetailChooser, ViewScale};

/// The picture the game is built for, 2234 pixels high, through the camera's 45 degrees.
fn scale() -> ViewScale {
  ViewScale::new(2234.0, 45.0_f64.to_radians())
}

#[test]
fn a_length_covers_fewer_pixels_the_further_it_is_and_more_on_a_taller_picture() {
  let scale = scale();
  // One meter at one meter: 2234 / (2 tan 22.5 degrees).
  let near = scale.pixels(1.0, 1.0);

  assert!((near - 2234.0 / (2.0 * 22.5_f64.to_radians().tan())).abs() < 1e-9);
  assert!((scale.pixels(1.0, 100.0) - near / 100.0).abs() < 1e-9);
  assert!((scale.pixels(3.0, 100.0) - 3.0 * near / 100.0).abs() < 1e-9);
  assert!(
    (ViewScale::new(1117.0, 45.0_f64.to_radians()).pixels(1.0, 1.0) - near / 2.0).abs() < 1e-9
  );
  // A narrower view enlarges.
  assert!(ViewScale::new(2234.0, 20.0_f64.to_radians()).pixels(1.0, 1.0) > near);
  // What the camera stands in is very large, never infinite or a division by nothing.
  assert!(scale.pixels(1.0, 0.0).is_finite() && scale.pixels(1.0, 0.0) > 1e6);
}

#[test]
fn the_coarsest_level_whose_error_stays_under_the_allowed_pixels_is_chosen() {
  let chooser = DetailChooser::new(0.5);
  let scale = scale();
  // Three coarser levels, straying 0.05, 0.2 and 0.8 m from the finest.
  let errors = [0.05, 0.2, 0.8];
  // One meter at d meters is 2696.7 / d pixels, so an error e is allowed from d = 5393 e.
  let level = |distance| chooser.by_error(&errors, distance, &scale, None);

  assert_eq!(level(10.0), 0);
  assert_eq!(level(269.0), 0);
  assert_eq!(level(271.0), 1);
  assert_eq!(level(1078.0), 1);
  assert_eq!(level(1080.0), 2);
  assert_eq!(level(4320.0), 3);
  // A thing with nothing coarser is always at its finest, and flat ground, which no level
  // gets wrong, is at its coarsest from the first meter.
  assert_eq!(chooser.by_error(&[], 5000.0, &scale, None), 0);
  assert_eq!(chooser.by_error(&[0.0, 0.0, 0.0], 1.0, &scale, None), 3);
}

#[test]
fn a_thing_near_the_line_between_two_levels_does_not_flicker() {
  let chooser = DetailChooser::new(0.5);
  let scale = scale();
  let errors = [0.05];
  // The line is at 269.7 m. A camera swaying two meters either side of it would change the
  // level every time without the band.
  let mut level = chooser.by_error(&errors, 268.0, &scale, None);
  let mut changes = 0;

  for step in 0..200 {
    let distance = 269.7 + if step % 2 == 0 { 2.0 } else { -2.0 };
    let next = chooser.by_error(&errors, distance, &scale, Some(level));

    changes += usize::from(next != level);
    level = next;
  }

  assert_eq!((level, changes), (0, 0));
  // Truly further off, a quarter beyond the line, it does go coarser, and it comes back at
  // the line itself.
  assert_eq!(chooser.by_error(&errors, 336.0, &scale, Some(0)), 0);
  assert_eq!(chooser.by_error(&errors, 338.0, &scale, Some(0)), 1);
  assert_eq!(chooser.by_error(&errors, 271.0, &scale, Some(1)), 1);
  assert_eq!(chooser.by_error(&errors, 269.0, &scale, Some(1)), 0);
  assert!((1.0 / DetailChooser::COARSER_ONLY_UNDER - 1.25).abs() < 1e-12);
}

#[test]
fn a_prop_is_given_its_level_by_how_many_pixels_it_covers() {
  let scale = scale();
  // Near, middle, far and horizon: the coarser three begin below 200, 60 and 12 pixels.
  let begins = [200.0, 60.0, 12.0];
  // A tree 8 m tall covers 21573 / d pixels.
  let level = |distance, previous| DetailChooser::by_size(8.0, distance, &scale, &begins, previous);

  assert_eq!(level(50.0, None), 0);
  assert_eq!(level(150.0, None), 1);
  assert_eq!(level(500.0, None), 2);
  assert_eq!(level(2000.0, None), 3);
  // At 110 m it covers 196 pixels: under the line, so middle for a tree first seen there,
  // and still near for one that was near, until it is under four fifths of the line.
  assert_eq!(level(110.0, None), 1);
  assert_eq!(level(110.0, Some(0)), 0);
  assert_eq!(level(136.0, Some(0)), 1);
  assert_eq!(level(110.0, Some(1)), 1);
  assert_eq!(level(107.0, Some(1)), 0);
}

#[test]
fn the_haze_leaves_all_of_a_thing_before_it_begins_none_where_it_is_complete_and_fades_between() {
  use render::HazeClarity;
  use rules::fog::Fog;

  let fog = Fog {
    near_meters: 100.0,
    far_meters: 700.0,
  };
  let haze = HazeClarity::of(&fog);
  let mut last = 1.0;
  let mut steps = 0;

  assert_eq!(haze.at(0.0), 1.0);
  assert_eq!(haze.at(100.0), 1.0);
  assert_eq!(haze.at(700.0), 0.0);
  assert_eq!(haze.at(5000.0), 0.0);
  // Halfway between, a smoothstep leaves half, as `haze_at` in frame.wgsl hazes half.
  assert!((haze.at(400.0) - 0.5).abs() < 1e-12);
  assert_eq!(
    haze.at(f64::NAN),
    1.0,
    "a distance that is not a number hides nothing"
  );
  assert_eq!(HazeClarity::clear().at(1e9), 1.0);

  for meters in (100..=700).step_by(25) {
    let left = haze.at(f64::from(meters));

    assert!(left <= last, "{meters} m");
    last = left;
    steps += 1;
  }

  assert_eq!(steps, 25);
}
