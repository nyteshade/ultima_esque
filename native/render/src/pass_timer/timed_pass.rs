//! The parts of a frame that are timed on the GPU.

/// One part of a frame whose GPU time is measured: one render pass, or a run of passes that
/// do one job between them (the glow is a dozen small passes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimedPass {
  /// Drawing one of the sun's shadow maps: 0 is the smallest and sharpest, round what the
  /// camera looks at.
  Shadow(usize),
  /// Choosing on the GPU which copies of the things on the land the last frame's surfaces
  /// left in sight (`OcclusionCull`).
  Cull,
  /// The picture as light: the ground, the avatar, the sky and the water, drawn in one
  /// pass. They cannot be timed apart: the GPU keeps a pass's samples by it while the pass
  /// lasts, and cutting it into four to time each made every one write its samples out and
  /// read them back, which cost more than the drawing.
  Picture,
  /// Soft shadow where surfaces crowd together.
  Occlusion,
  /// The picture's depth reduced to the farthest surface over each square, at every size,
  /// for the next frame to cull by.
  Depths,
  /// The glow round what is very bright.
  Bloom,
  /// Putting it together for the screen: tone curve, darker corners and the overlay.
  Output,
}

impl TimedPass {
  /// How many shadow maps are drawn, and so timed.
  pub const SHADOWS: usize = 4;

  /// How many parts there are.
  pub const COUNT: usize = Self::SHADOWS + 6;

  /// Every part, in the order a frame runs them. A part's place in this list is its
  /// [`TimedPass::index`].
  pub const ALL: [Self; Self::COUNT] = [
    Self::Shadow(0),
    Self::Shadow(1),
    Self::Shadow(2),
    Self::Shadow(3),
    Self::Cull,
    Self::Picture,
    Self::Occlusion,
    Self::Depths,
    Self::Bloom,
    Self::Output,
  ];

  /// The part's place in [`TimedPass::ALL`]. A shadow map beyond the last counts as the
  /// last.
  #[must_use]
  pub fn index(self) -> usize {
    match self {
      Self::Shadow(cascade) => cascade.min(Self::SHADOWS - 1),
      Self::Cull => Self::SHADOWS,
      Self::Picture => Self::SHADOWS + 1,
      Self::Occlusion => Self::SHADOWS + 2,
      Self::Depths => Self::SHADOWS + 3,
      Self::Bloom => Self::SHADOWS + 4,
      Self::Output => Self::SHADOWS + 5,
    }
  }

  /// A short name for a report's row or a log's column: lower case, no spaces.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Shadow(0) => "shadow0",
      Self::Shadow(1) => "shadow1",
      Self::Shadow(2) => "shadow2",
      Self::Shadow(_) => "shadow3",
      Self::Cull => "cull",
      Self::Picture => "picture",
      Self::Occlusion => "occlusion",
      Self::Depths => "depths",
      Self::Bloom => "bloom",
      Self::Output => "output",
    }
  }
}
