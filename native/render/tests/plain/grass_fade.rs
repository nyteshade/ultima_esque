//! How ground cover thins and fades with distance, and with its size on screen.

use render::{
  FAR_KEPT, FAR_REACH_RADII, GONE_BELOW_BLADE_PIXELS, THIN_SHARE, WHOLE_FROM_BLADE_PIXELS,
  blade_pixels, clump_fade, cover_fade, kept_share, seen_share, widening,
};
use rules::grass::{FADE_FROM, RADIUS};

/// Steps a sweep is cut into.
const STEPS: u32 = 2000;

/// The numbers from 0 to `most` a sweep visits.
fn sweep(most: f64) -> impl Iterator<Item = f64> {
  (0..=STEPS).map(move |step| most * f64::from(step) / f64::from(STEPS))
}

#[test]
fn the_cover_is_whole_where_the_rule_has_it_whole_and_gone_at_the_far_reach() {
  let far = RADIUS * FAR_REACH_RADII;

  assert_eq!(cover_fade(0.0), 1.0);
  assert_eq!(cover_fade(RADIUS * FADE_FROM), 1.0);
  assert!(cover_fade(RADIUS * FADE_FROM + 1.0) < 1.0);
  // At the rule's radius the share that stands on is what is left, and it is whole until
  // its own fade begins.
  assert_eq!(kept_share(cover_fade(RADIUS)), FAR_KEPT);
  assert_eq!(kept_share(cover_fade(far * FADE_FROM)), FAR_KEPT);
  assert_eq!(cover_fade(far), 0.0);
  assert_eq!(cover_fade(far * 2.0), 0.0);
}

#[test]
fn the_cover_never_grows_with_distance() {
  let fades: Vec<f64> = sweep(RADIUS * FAR_REACH_RADII * 1.1)
    .map(cover_fade)
    .collect();

  assert_eq!(fades.len(), STEPS as usize + 1);
  assert!(fades.windows(2).all(|pair| pair[1] <= pair[0]));
}

#[test]
fn every_clump_is_whole_in_whole_cover_and_gone_where_the_cover_is() {
  for rank in sweep(1.0).filter(|rank| *rank < 1.0) {
    assert_eq!(clump_fade(1.0, rank), 1.0, "rank {rank}");
    assert_eq!(clump_fade(0.0, rank), 0.0, "rank {rank}");
  }
}

#[test]
fn a_clump_shows_exactly_while_its_rank_is_below_the_share_kept() {
  let mut checked = 0;

  for fade in sweep(1.0) {
    for rank in sweep(1.0).step_by(40).filter(|rank| *rank < 1.0) {
      // Whatever shows is among the clumps kept, and all that are kept show: but for a
      // clump whose rank is the share itself to the last bit, which shows nothing or a
      // millionth of a millionth of itself.
      if clump_fade(fade, rank) > 0.0 {
        assert!(rank < kept_share(fade) + 1e-12, "fade {fade}, rank {rank}");
      } else {
        assert!(rank >= kept_share(fade) - 1e-12, "fade {fade}, rank {rank}");
      }

      checked += 1;
    }
  }

  assert!(checked > 100_000);
}

#[test]
fn a_clump_grows_and_shrinks_without_a_jump_as_the_avatar_walks() {
  // One step of the sweep is 14 cm of ground: no clump changes by more than a tenth of
  // itself over it, anywhere from the avatar's feet to the far reach.
  let most = RADIUS * FAR_REACH_RADII;
  let places: Vec<f64> = sweep(most).collect();

  for rank in [0.0, 0.1, 0.24, 0.25, 0.5, 0.9, 0.999] {
    let shown: Vec<f64> = places
      .iter()
      .map(|place| clump_fade(cover_fade(*place), rank))
      .collect();
    let largest = shown
      .windows(2)
      .map(|pair| (pair[1] - pair[0]).abs())
      .fold(0.0, f64::max);

    assert!(shown.windows(2).all(|pair| pair[1] <= pair[0]));
    assert!(largest < 0.1, "rank {rank} jumps by {largest}");
  }
}

#[test]
fn the_clumps_left_standing_are_widened_to_cover_the_ground_the_whole_did() {
  // From whole down to the share that stands on, the share kept times the square of how
  // much wider each is drawn stays 1; below that the cover is meant to fade, and no
  // clump is widened further.
  for fade in sweep(1.0) {
    let covered = kept_share(fade) * widening(fade) * widening(fade);

    if kept_share(fade) >= FAR_KEPT {
      assert!(
        (covered - 1.0).abs() < 1e-12,
        "fade {fade} covers {covered}"
      );
    } else {
      assert_eq!(widening(fade), widening(0.0), "fade {fade}");
      assert!(covered < 1.0);
    }
  }

  assert_eq!(widening(1.0), 1.0);
  assert_eq!(widening(FAR_KEPT * THIN_SHARE), 2.0);
}

#[test]
fn a_blade_goes_between_a_quarter_and_half_a_pixel_wide() {
  // A blade 7.5 cm wide, 100 m off, in a picture 1080 pixels high through 45 degrees.
  let half = (45.0_f64.to_radians() / 2.0).tan();
  let pixels = blade_pixels(0.075, 100.0, 1080.0, half);

  assert!((pixels - 0.075 * 1080.0 / (2.0 * half * 100.0)).abs() < 1e-12);
  assert!(pixels > 0.9 && pixels < 1.0);
  // Twice as far is half as wide; twice the picture is twice as wide.
  assert!((blade_pixels(0.075, 200.0, 1080.0, half) - pixels / 2.0).abs() < 1e-12);
  assert!((blade_pixels(0.075, 100.0, 2160.0, half) - pixels * 2.0).abs() < 1e-12);

  assert_eq!(seen_share(GONE_BELOW_BLADE_PIXELS), 0.0);
  assert_eq!(seen_share(WHOLE_FROM_BLADE_PIXELS), 1.0);
  assert_eq!(seen_share(pixels), 1.0);
  assert_eq!(seen_share(f64::INFINITY), 1.0);

  let between = seen_share((GONE_BELOW_BLADE_PIXELS + WHOLE_FROM_BLADE_PIXELS) / 2.0);

  assert!(between > 0.0 && between < 1.0);
}
