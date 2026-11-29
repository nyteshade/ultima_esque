//! The share of the window's size the picture is drawn at when nothing says.

use render::TargetShape;

/// The most pixels the window's picture is drawn with when `--render-scale` does not say:
/// 3840 by 2160, a 4K panel's own. A desktop drawn at more pixels than its panel has (on
/// a 4K panel macOS's "looks like 3200 by 1800" is drawn at 6400 by 3600) is shrunk back
/// onto the panel by the display, so a picture drawn at more than the panel's pixels is
/// mostly work nobody sees: at 6400 by 3600, nearly three times the pixels of the panel.
/// The built-in display of the M3 Max (3456 by 2234) and smaller ones are drawn whole.
pub const MOST_WINDOW_PIXELS: f64 = 3840.0 * 2160.0;

/// The largest share of the screen's size along each side the window draws its picture at
/// when `--render-scale` does not say: 0.85, so that the models can be built at twice their
/// triangles (`WINDOW_QUALITY`) and the picture still holds 60 frames a second. Measured on
/// an M3 Max at 3456 by 2234 on the town-on-foot bench route: 3.81 M triangles a frame, a
/// median frame of 11.4 ms and 35 frames over 16.67 ms of 4509, against 2.75 M, 12.4 ms and
/// 37 at the stock triangle budget and the whole screen. The picture is brought back up to
/// the screen's size as it is put on it, so what is lost is sharpness, not size.
pub const MOST_WINDOW_SCALE: f64 = 0.85;

/// The share of a screen `width` by `height` pixels along each side the window draws its
/// picture at when the player has not chosen one: [`MOST_WINDOW_SCALE`], or less where
/// [`MOST_WINDOW_PIXELS`] holds fewer pixels than that.
#[must_use]
pub fn fitted_scale(width: u32, height: u32) -> f64 {
  let pixels = f64::from(width) * f64::from(height);
  let by_pixels = (MOST_WINDOW_PIXELS / pixels.max(1.0)).sqrt();

  by_pixels.min(MOST_WINDOW_SCALE)
}

/// The share of `screen`'s size along each side the window draws its picture at, when the
/// player has not chosen one ([`fitted_scale`]), brought up to the screen's size as the
/// picture is put on it.
#[must_use]
pub fn fitted_render_scale(screen: TargetShape) -> f64 {
  fitted_scale(screen.width, screen.height)
}
