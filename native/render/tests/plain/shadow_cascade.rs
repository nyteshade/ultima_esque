//! The ground a shadow map covers: that it holds what it should, and that its texels stay
//! still on the ground while the camera moves.

use glam::Vec4;
use render::{
  CASCADE_COUNT, CASCADE_RATIO, GroundSpan, ShadowCascade, narrow, shadow_cascades, shadow_reach,
};

/// Texels along a side of the maps in these tests.
const MAP_TEXELS: f64 = 2048.0;

/// A late-afternoon sun: toward the west and a little south, 30 degrees up.
const SUN: [f64; 3] = [-0.75, 0.5, 0.433];

/// Ground from sea level to a 300 m peak.
const SPAN: GroundSpan = GroundSpan {
  lowest_meters: 0.0,
  highest_meters: 300.0,
};

/// A map reaching `half` meters round a focus 40 m up, for a camera at `camera_place`.
fn cascade(camera_place: (f64, f64), focus: [f64; 3], half: f64) -> ShadowCascade {
  ShadowCascade::fit(SUN, focus, camera_place, half, SPAN, 2240.0, MAP_TEXELS)
}

/// Where a point lands on the map, in texels across and down, and its depth.
fn on_map(cascade: &ShadowCascade, point: [f64; 3]) -> [f64; 3] {
  let [x, y, z] = point.map(narrow);
  let at = cascade.to_map() * Vec4::new(x, y, z, 1.0);

  [
    f64::from(at.x) * MAP_TEXELS,
    f64::from(at.y) * MAP_TEXELS,
    f64::from(at.z),
  ]
}

#[test]
fn the_focus_is_in_the_middle_of_the_map_and_the_edges_are_the_reach_away() {
  let map = cascade((1000.0, 2000.0), [30.0, 40.0, -50.0], 100.0);
  let [across, up, _] = map.place_of([30.0, 40.0, -50.0]);

  // Moved by less than a texel to sit on the grid.
  assert!(across.abs() <= map.texel_meters() && up.abs() <= map.texel_meters());
  assert_eq!(
    map.texel_meters().to_bits(),
    (200.0_f64 / MAP_TEXELS).to_bits()
  );

  let [x, y, depth] = on_map(&map, [30.0, 40.0, -50.0]);

  assert!((x - MAP_TEXELS / 2.0).abs() <= 1.0 && (y - MAP_TEXELS / 2.0).abs() <= 1.0);
  assert!(depth > 0.0 && depth < 1.0);
}

#[test]
fn nearer_the_sun_is_a_smaller_depth_and_the_whole_ground_span_is_inside() {
  let map = cascade((0.0, 0.0), [0.0, 40.0, 0.0], 100.0);
  let toward_sun = on_map(&map, [SUN[0] * 50.0, 40.0 + SUN[1] * 50.0, SUN[2] * 50.0]);
  let away = on_map(&map, [-SUN[0] * 50.0, 40.0 - SUN[1] * 50.0, -SUN[2] * 50.0]);

  assert!(toward_sun[2] < away[2]);

  // The peak and the sea floor straight above and below the focus are both in the map.
  for height in [0.0, 300.0] {
    let [_, _, depth] = on_map(&map, [0.0, height, 0.0]);

    assert!(
      depth > 0.0 && depth < 1.0,
      "height {height} is at depth {depth}"
    );
  }
}

#[test]
fn a_point_of_the_ground_stays_on_the_same_texel_as_the_camera_moves() {
  // A rock at a fixed place on the map, seen by a camera that moves in steps that are not
  // whole texels. The map's focus moves with the camera.
  let rock = [1234.5, 12.0, 987.25];
  let places = [
    (1200.0, 950.0),
    (1200.013, 950.0),
    (1200.37, 950.21),
    (1203.11, 948.77),
    (1217.9, 961.3),
  ];
  let fraction = |camera: (f64, f64)| {
    let map = cascade(camera, [10.0, 40.0, -20.0], 50.0);
    let [x, y, _] = on_map(&map, [rock[0] - camera.0, rock[1], rock[2] - camera.1]);

    [x.rem_euclid(1.0), y.rem_euclid(1.0)]
  };
  let [first_x, first_y] = fraction(places[0]);

  for camera in places {
    let [x, y] = fraction(camera);
    // Single-precision matrices leave a few thousandths of a texel of noise.
    let apart = |a: f64, b: f64| ((a - b).abs()).min(1.0 - (a - b).abs());

    assert!(
      apart(x, first_x) < 0.02 && apart(y, first_y) < 0.02,
      "at {camera:?} the rock is {x:.3}, {y:.3} into its texel, not {first_x:.3}, {first_y:.3}"
    );
  }
}

#[test]
fn a_box_in_the_column_may_cast_and_one_beside_or_beyond_it_may_not() {
  let map = cascade((0.0, 0.0), [0.0, 40.0, 0.0], 100.0);

  assert!(map.may_hold_box([-10.0, 0.0, -10.0], [10.0, 80.0, 10.0]));
  // A hill up-sun whose top reaches into the light that falls on the column.
  assert!(map.may_hold_box([-320.0, 0.0, 150.0], [-280.0, 250.0, 200.0]));
  // The same hill, but low: the light that reaches the column passes over it.
  assert!(!map.may_hold_box([-320.0, 0.0, 150.0], [-280.0, 20.0, 200.0]));
  // Far off to one side.
  assert!(!map.may_hold_box([900.0, 0.0, 900.0], [950.0, 80.0, 950.0]));
}

#[test]
fn the_four_maps_nest_each_three_times_the_one_inside_it() {
  let maps = shadow_cascades(
    SUN,
    [0.0, 40.0, 0.0],
    (0.0, 0.0),
    540.0,
    SPAN,
    2240.0,
    MAP_TEXELS,
  );

  assert_eq!(maps.len(), CASCADE_COUNT);
  assert_eq!(maps[3].half_meters().to_bits(), 540.0_f64.to_bits());

  for pair in maps.windows(2) {
    assert!((pair[1].half_meters() / pair[0].half_meters() - CASCADE_RATIO).abs() < 1e-12);
  }

  assert!((maps[0].half_meters() - 20.0).abs() < 1e-9);
}

#[test]
fn shadows_reach_as_far_as_the_browser_versions_square_rounded_up_to_a_step() {
  // The browser version: 1.15 times the camera's distance, from 50 m to 560 m.
  for distance in [0.0, 10.0, 48.0, 133.0, 300.0, 499.3, 772.0, 5000.0] {
    let asked = (distance * 1.15_f64).clamp(50.0, 560.0);
    let reach = shadow_reach(distance);

    assert!(reach >= asked, "{distance}: {reach} is short of {asked}");
    assert!(
      reach < asked * 1.4143,
      "{distance}: {reach} is too far past {asked}"
    );
    // A whole number of half-doublings.
    assert!(((reach.log2() * 2.0).round() - reach.log2() * 2.0).abs() < 1e-9 || reach == asked);
  }

  // While the camera eases between two steps the maps keep their size.
  assert_eq!(shadow_reach(100.0).to_bits(), shadow_reach(105.0).to_bits());
}

#[test]
fn a_ball_is_held_when_any_of_it_reaches_into_the_column() {
  // Light straight from the south-west and above; a column 50 m either side of the origin.
  let cascade = ShadowCascade::fit(
    [-0.5, 0.7, 0.5],
    [0.0, 0.0, 0.0],
    (0.0, 0.0),
    50.0,
    GroundSpan::EMPTY.with(0.0, 20.0),
    2240.0,
    2048.0,
  );

  assert!(cascade.may_hold_ball([0.0, 5.0, 0.0], 1.0));
  // Well outside to the north-west, across the light.
  assert!(!cascade.may_hold_ball([-300.0, 5.0, -300.0], 5.0));
  // The same place holds a ball wide enough to reach back in.
  assert!(cascade.may_hold_ball([-300.0, 5.0, -300.0], 400.0));
  // Whatever a box holds, a ball round the box's middle that holds the box does too.
  assert!(cascade.may_hold_box([-10.0, 0.0, -10.0], [10.0, 20.0, 10.0]));
  assert!(cascade.may_hold_ball([0.0, 10.0, 0.0], 18.0));
}
