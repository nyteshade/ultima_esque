//! Which corner of the picture a panel of text stands in.

/// The corner of the picture a panel of text stands in, a margin in from both its edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelCorner {
  /// Top left, where the browser version keeps its readout (`#hud`).
  TopLeft,
  /// Top right.
  TopRight,
  /// Bottom left, where the browser version keeps its help line (`#help`).
  BottomLeft,
}
