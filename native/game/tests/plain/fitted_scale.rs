//! The share of the window's size its picture is drawn at when `--render-scale` does not
//! say: at most 0.85 of it, or less where a 4K panel's pixels hold fewer.

use game::{MOST_WINDOW_PIXELS, MOST_WINDOW_SCALE, fitted_scale};

/// The built-in display of the M3 Max the figures were measured on, in pixels.
const BUILT_IN: (u32, u32) = (3456, 2234);

/// The owner's 4K display, driven at 6400 by 3600 by the system's "looks like 3200 by 1800".
const FOUR_K_DRIVEN_LARGE: (u32, u32) = (6400, 3600);

#[test]
fn the_window_draws_at_most_085_of_the_screen_along_each_side() {
  // The built-in panel is smaller than a 4K one, so the 0.85 cap is what holds.
  assert_eq!(
    fitted_scale(BUILT_IN.0, BUILT_IN.1).to_bits(),
    MOST_WINDOW_SCALE.to_bits()
  );
  assert_eq!(MOST_WINDOW_SCALE.to_bits(), 0.85_f64.to_bits());
  // A small window is drawn at the same share: the cap is not a pixel count.
  assert_eq!(
    fitted_scale(800, 600).to_bits(),
    MOST_WINDOW_SCALE.to_bits()
  );
}

#[test]
fn a_screen_with_more_pixels_than_a_4k_panel_is_drawn_at_less_than_085() {
  // 6400 by 3600 is 23.04 M pixels against the panel's 8.29 M: 0.6 along each side.
  let large = fitted_scale(FOUR_K_DRIVEN_LARGE.0, FOUR_K_DRIVEN_LARGE.1);

  assert!((large - 0.6).abs() < 1e-9, "{large}");
  assert!(large < MOST_WINDOW_SCALE);
  // The smaller of the two caps is the one that holds, at every size.
  for (width, height) in [(1920, 1080), BUILT_IN, (3840, 2160), FOUR_K_DRIVEN_LARGE] {
    let scale = fitted_scale(width, height);
    let by_pixels = (MOST_WINDOW_PIXELS / (f64::from(width) * f64::from(height))).sqrt();

    assert!(
      scale <= MOST_WINDOW_SCALE && scale <= by_pixels,
      "{width}x{height}"
    );
    assert!(scale > 0.0, "{width}x{height}");
  }
}

#[test]
fn a_screen_of_no_pixels_at_all_is_still_drawn_at_a_share_above_none() {
  // A minimized window reports no size; the share stays a real number.
  let scale = fitted_scale(0, 0);

  assert!(scale.is_finite() && scale > 0.0 && scale <= MOST_WINDOW_SCALE);
}
