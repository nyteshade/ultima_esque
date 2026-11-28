//! Handing a frame to the display, and the first view drawn until the GPU is up to speed.

use crate::game_error::GameError;
use crate::window::window_session::WindowSession;

/// Draws the frame and hands it to the display, and says how long the display took to hand
/// over the picture to draw into, in seconds; `None` when it gave nothing to draw into.
///
/// The first view is drawn until the GPU is up to speed before it is shown, so that the
/// frames a player sees move are ordinary ones: the GPU stood idle while the ground was
/// built and has just been handed all of it.
///
/// # Errors
///
/// [`GameError::Render`] when the drawing fails.
pub(in crate::window) fn present(
  session: &mut WindowSession,
  first: bool,
) -> Result<Option<f64>, GameError> {
  let window = &session.window;
  let shown = session.surface.draw_and_present(
    &session.gpu,
    &session.scene,
    session.timer.as_mut(),
    first,
    || window.pre_present_notify(),
  )?;

  Ok(shown.map(|waited| waited.as_secs_f64()))
}
