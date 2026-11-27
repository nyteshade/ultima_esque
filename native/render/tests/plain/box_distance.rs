//! How far the eye is from the box a turned, scaled copy of a model fills.

use render::{PlacedThing, distance_to_turned_box};

/// A box 2 m wide (east-west), 4 m tall and 6 m deep, standing on its origin.
const LOW: [f32; 3] = [-1.0, 0.0, -3.0];
/// See [`LOW`].
const HIGH: [f32; 3] = [1.0, 4.0, 3.0];

/// No turn at all.
const UNTURNED: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

#[test]
fn from_inside_the_box_it_is_no_distance_and_from_outside_the_nearest_face_or_corner() {
  assert_eq!(
    distance_to_turned_box([0.0, 2.0, 0.0], UNTURNED, LOW, HIGH),
    0.0
  );
  // 4 m east of the east face, at mid height.
  assert!((distance_to_turned_box([5.0, 2.0, 0.0], UNTURNED, LOW, HIGH) - 4.0).abs() < 1e-6);
  // 3 m east and 4 m above the top east edge: 5 m to the edge.
  assert!((distance_to_turned_box([4.0, 8.0, 0.0], UNTURNED, LOW, HIGH) - 5.0).abs() < 1e-6);
}

#[test]
fn a_box_turned_a_quarter_turn_lies_along_the_other_axis() {
  let quarter = PlacedThing::turned_about_vertical(std::f64::consts::FRAC_PI_2);

  // Turned, the box's 6 m depth runs east and west: 5 m east is 2 m from its end, and 5 m
  // south is 4 m from its side.
  assert!((distance_to_turned_box([5.0, 2.0, 0.0], quarter, LOW, HIGH) - 2.0).abs() < 1e-5);
  assert!((distance_to_turned_box([0.0, 2.0, 5.0], quarter, LOW, HIGH) - 4.0).abs() < 1e-5);
}

#[test]
fn the_box_is_never_nearer_than_the_ball_round_it_and_from_a_third_of_the_way_round_a_meter_further()
 {
  // The ball about the box's middle, as the things renderer measures to it.
  let middle = [0.0, 2.0, 0.0];
  let radius = (1.0_f64 + 4.0 + 9.0).sqrt();
  let mut further = 0;
  let mut tried = 0;

  for step in 0..64 {
    let angle = f64::from(step) * std::f64::consts::TAU / 64.0;
    let eye = [20.0 * angle.cos(), 1.7, 20.0 * angle.sin()];
    let to_ball =
      ((eye[0] - middle[0]).powi(2) + (eye[1] - middle[1]).powi(2) + (eye[2] - middle[2]).powi(2))
        .sqrt()
        - radius;
    let to_box = distance_to_turned_box(eye, UNTURNED, LOW, HIGH);

    assert!(to_box >= to_ball - 1e-6, "at {angle}");

    if to_box > to_ball + 1.0 {
      further += 1;
    }

    tried += 1;
  }

  assert_eq!(tried, 64);
  assert!(further > 21, "only {further} of 64 a meter or more further");
}
