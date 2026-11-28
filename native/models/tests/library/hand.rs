//! Tests of a person's hands: their size against real hands, five fingers that can be told
//! apart, the thumb on the right side for each hand, and a close fit round a carried
//! handle.

use models::{Hand, HandGrip, HandSize, Hung, Lod, hand};

/// How long an adult man's hand is, wrist crease to middle fingertip, in metres: 18 to
/// 19.5 cm.
const MANS_LENGTH: (f64, f64) = (0.18, 0.195);

/// How wide an adult man's palm is across the knuckles, in metres: 8 to 9 cm.
const MANS_WIDTH: (f64, f64) = (0.08, 0.09);

/// How long an adult woman's hand is, wrist crease to middle fingertip, in metres: 16.5 to
/// 18 cm.
const WOMANS_LENGTH: (f64, f64) = (0.165, 0.18);

/// How wide an adult woman's palm is across the knuckles, in metres: 7 to 8 cm.
const WOMANS_WIDTH: (f64, f64) = (0.07, 0.08);

/// The most the coarser steps of detail may differ from the near one in size, as a share of
/// it.
const SAME_SIZE: f64 = 0.1;

/// How far outside a measured range a size taken from the mesh may fall, in metres: the
/// corners of a mesh are rounded to the nearest `f32`, and a hand may be built at the very
/// edge of its range.
const SLACK: f64 = 0.001;

/// The closest two fingertips of one hand may be and still be told apart, in metres.
const APART: f64 = 0.01;

/// How far a finger's middle line may stand off a handle it holds, in metres, over the
/// handle's own radius: the finger's own thickness and a centimetre of slack.
const NEAR_THE_HANDLE: f64 = 0.012;

/// The bone a hand hangs on in these tests: the left elbow.
const BONE: usize = 6;

/// Every step of detail a person's rungs are built at, nearest first: each level and the
/// rung halfway to the next.
fn steps() -> Vec<models::Detail> {
  let mut steps = Vec::new();

  for lod in Lod::ALL {
    steps.push(models::Detail::stock(lod));

    if lod != Lod::Horizon {
      steps.push(models::Detail::between(lod, 1.0, 2.0));
    }
  }

  steps
}

/// A hand built as one of `size`, on `side`, at `detail`, held as `grip` says.
fn built(side: f64, detail: models::Detail, grip: HandGrip, size: HandSize) -> Hand {
  hand(side, detail, grip, size, Hung::on(BONE))
}

/// The corners of the box every corner of `hand`'s mesh fits in.
fn box_of(hand: &Hand) -> ([f64; 3], [f64; 3]) {
  let mut low = [f64::MAX; 3];
  let mut high = [f64::MIN; 3];

  for vertex in &hand.mesh.vertices {
    for (at, value) in vertex.position.iter().enumerate() {
      low[at] = low[at].min(f64::from(*value));
      high[at] = high[at].max(f64::from(*value));
    }
  }

  (low, high)
}

#[test]
fn a_hand_is_as_long_and_as_wide_as_a_real_one() {
  for (name, size, length, width) in [
    ("man", HandSize::MANS, MANS_LENGTH, MANS_WIDTH),
    ("woman", HandSize::WOMANS, WOMANS_LENGTH, WOMANS_WIDTH),
    ("shared", HandSize::SHARED, MANS_LENGTH, WOMANS_WIDTH),
  ] {
    let hand = built(
      1.0,
      models::Detail::stock(Lod::Near),
      HandGrip::Relaxed,
      size,
    );

    // The palm's width is how far the palm's own band of the hand reaches across the hand,
    // which is forward and back of the person once the hand is on the right arm.
    let across = palm_width(&hand);
    let reach = (hand.fingertips[1].y - hand.wrist.y).abs();

    println!(
      "{name}: length {:.4} m, palm {:.4} m wide",
      hand.length, across
    );

    assert!(
      hand.length >= length.0 - SLACK && hand.length <= length.1 + SLACK,
      "{name}: a hand {:.4} m long",
      hand.length
    );
    assert!(
      across >= width.0 - SLACK && across <= width.1 + SLACK,
      "{name}: a palm {across:.4} m wide"
    );
    // A hand is a little short of its own length when it is curled, and never shorter than
    // four fifths of it.
    assert!(
      reach > hand.length * 0.8 && reach <= hand.length * 1.02,
      "{name}: the middle fingertip reaches {reach:.4} m"
    );
  }
}

/// How far below the wrist crease the palm's own band lies, in metres: from just under the
/// crease down to the knuckles, which keeps the fingers and the thumb's tip out of it.
const PALM_BAND: (f64, f64) = (0.075, 0.11);

/// How wide the palm's own band of `hand` is, in metres: the reach of its corners across the
/// hand, which is the person's forward and back for a hand on the right arm.
fn palm_width(hand: &Hand) -> f64 {
  let low = hand.wrist.y - PALM_BAND.1;
  let high = hand.wrist.y - PALM_BAND.0;
  let mut near = f64::MAX;
  let mut far = f64::MIN;

  for vertex in &hand.mesh.vertices {
    let y = f64::from(vertex.position[1]);
    // Across the hand, less the thumb, which reaches past the palm's own edge.
    let across = f64::from(vertex.position[2]) - hand.wrist.z;

    if y >= low && y <= high && across.abs() <= PALM_HALF_LIMIT {
      near = near.min(across);
      far = far.max(across);
    }
  }

  far - near
}

/// The furthest any corner of the palm may lie from the hand's middle line, in metres: a
/// little over half the widest palm measured, which keeps the thumb out of the count.
const PALM_HALF_LIMIT: f64 = 0.045;

#[test]
fn a_near_hand_has_five_fingertips_that_can_be_told_apart() {
  for side in [-1.0, 1.0] {
    let hand = built(
      side,
      models::Detail::stock(Lod::Near),
      HandGrip::Relaxed,
      HandSize::SHARED,
    );

    for (at, tip) in hand.fingertips.iter().enumerate() {
      for (other, second) in hand.fingertips.iter().enumerate().skip(at + 1) {
        let apart = (*tip - *second).length();

        assert!(
          apart > APART,
          "side {side}: fingertip {at} and {other} are {apart:.4} m apart"
        );
      }
    }
  }
}

#[test]
fn the_left_hand_is_the_right_one_mirrored_and_the_thumb_faces_forward() {
  let left = built(
    -1.0,
    models::Detail::stock(Lod::Near),
    HandGrip::Relaxed,
    HandSize::SHARED,
  );
  let right = built(
    1.0,
    models::Detail::stock(Lod::Near),
    HandGrip::Relaxed,
    HandSize::SHARED,
  );

  for (at, (a, b)) in left
    .fingertips
    .iter()
    .zip(right.fingertips.iter())
    .enumerate()
  {
    let mirrored =
      (-a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9;

    assert!(mirrored, "fingertip {at} is not mirrored: {a:?} and {b:?}");
  }

  for hand in [&left, &right] {
    // The little finger is the one furthest back; the thumb points forward from the palm.
    let little = hand.fingertips[3];
    let thumb = hand.fingertips[4];

    assert!(
      thumb.z > little.z + APART,
      "the thumb sits behind the little finger: {thumb:?} against {little:?}"
    );
    assert!(
      thumb.y > hand.fingertips[1].y,
      "the thumb ends below the middle fingertip"
    );
  }
}

#[test]
fn a_closed_hand_wraps_a_handle_it_carries() {
  for side in [-1.0, 1.0] {
    let holding = built(
      side,
      models::Detail::stock(Lod::Near),
      HandGrip::Holding,
      HandSize::SHARED,
    );
    let handle = holding.handle.expect("a closed hand has a handle");
    let along = handle.to - handle.from;
    let length = along.dot(along);

    for (at, finger) in holding.fingers.iter().enumerate() {
      let nearest = finger
        .iter()
        .map(|&point| {
          let share = (point - handle.from).dot(along) / length;
          let on_the_line = handle.from + along * share.clamp(0.0, 1.0);

          (point - on_the_line).length()
        })
        .fold(f64::MAX, f64::min);

      println!(
        "side {side}, finger {at}: {:.4} m from the handle's middle",
        nearest
      );

      assert!(
        nearest - handle.radius < NEAR_THE_HANDLE,
        "side {side}: finger {at} stands {:.4} m off a handle of {:.4} m",
        nearest - handle.radius,
        handle.radius
      );
      assert!(
        nearest > handle.radius,
        "side {side}: finger {at} is inside the handle"
      );
    }
  }
}

#[test]
fn every_step_of_detail_is_about_the_same_size() {
  let near = built(
    1.0,
    models::Detail::stock(Lod::Near),
    HandGrip::Relaxed,
    HandSize::SHARED,
  );
  let (near_low, near_high) = box_of(&near);
  let near_size = [0, 1, 2].map(|at| near_high[at] - near_low[at]);

  for detail in steps() {
    let hand = built(1.0, detail, HandGrip::Relaxed, HandSize::SHARED);
    let (low, high) = box_of(&hand);

    for at in 0..3 {
      let size = high[at] - low[at];
      let off = (size - near_size[at]).abs() / near_size[at].max(f64::EPSILON);

      assert!(
        off < SAME_SIZE,
        "from {:?}: {size:.4} m across, against {:.4} m up close",
        detail.from_metres(),
        near_size[at]
      );
    }

    println!(
      "hand from {:>5.1} m: {:>5} triangles",
      detail.from_metres(),
      hand.mesh.triangle_count()
    );
  }
}
