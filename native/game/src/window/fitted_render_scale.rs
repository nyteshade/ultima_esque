//! The share of the window's size the picture is drawn at when nothing says.

use render::TargetShape;

/// The most pixels the window's picture is drawn with when `--render-scale` does not say:
/// 3840 by 2160, a 4K panel's own. A desktop drawn at more pixels than its panel has (on
/// a 4K panel macOS's "looks like 3200 by 1800" is drawn at 6400 by 3600) is shrunk back
/// onto the panel by the display, so a picture drawn at more than the panel's pixels is
/// mostly work nobody sees: at 6400 by 3600, nearly three times the pixels of the panel.
/// The built-in display of the M3 Max (3456 by 2234) and smaller ones are drawn whole.
pub const MOST_WINDOW_PIXELS: f64 = 3840.0 * 2160.0;

/// The share of `screen`'s size along each side the window draws its picture at, when the
/// player has not chosen one: the whole of it, or as much as [`MOST_WINDOW_PIXELS`] holds,
/// brought up to the screen's size as the picture is put on it.
#[must_use]
pub fn fitted_render_scale(screen: TargetShape) -> f64 {
  let pixels = f64::from(screen.width) * f64::from(screen.height);

  (MOST_WINDOW_PIXELS / pixels.max(1.0)).sqrt().min(1.0)
}
