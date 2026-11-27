//! A panel of text to show over the picture.

use super::panel_corner::PanelCorner;
use super::panel_style::PanelStyle;

/// Some lines of text on a rounded, see-through plate in one corner of the picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextPanel {
  /// The lines, top to bottom. An empty line keeps its height, as a blank line does on the
  /// page. A panel with no line that holds anything is not shown.
  pub lines: Vec<String>,
  /// The corner it stands in.
  pub corner: PanelCorner,
  /// How it looks.
  pub style: PanelStyle,
}
