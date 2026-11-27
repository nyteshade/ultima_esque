//! How large text is drawn in a picture that no window shows.

/// Pixels per CSS pixel that text is drawn at in a screenshot and in the bench with no
/// window, which have no display to ask: the scale macOS gives the built-in Retina panel
/// this program is built on (3456 by 2234 pixels shown as 1728 by 1117 points), so a
/// picture's text is the size the window's would be there.
pub const PICTURE_SCALE: f64 = 2.0;
