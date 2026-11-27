//! Which level of detail a thing is drawn with, and how it changes from one to the next.

use models::LodChain;

use crate::detail::{DetailChooser, ViewScale};

/// How many levels of detail a model is drawn at: every rung of its `models::LodChain`,
/// the four levels and the rung between each two.
pub const THING_LEVELS: usize = LodChain::RUNGS;

/// Height of the picture the models' levels are worked out for, in pixels. Same value as
/// `SCREEN_PIXELS_TALL` in `models/src/detail/detail.rs`.
const MODELLED_PIXELS_TALL: f64 = 2234.0;

/// The field of view the models' levels are worked out for, top to bottom, in degrees.
/// Same value as `FIELD_OF_VIEW_DEGREES` in `models/src/detail/detail.rs`.
const MODELLED_FIELD_OF_VIEW_DEGREES: f64 = 60.0;

/// How long a thing takes to change from one level of detail to the next, in seconds. The
/// two levels are both drawn meanwhile, each on the pixels the other leaves, so nothing
/// pops. A third of a second is over before the eye settles on the thing and is twenty
/// frames at a 60 Hz display, enough steps that the change reads as a dissolve.
pub const LEVEL_FADE_SECONDS: f64 = 1.0 / 3.0;

/// A thing narrower than this on screen, in pixels, is not drawn: at two pixels it is a
/// dot whose shape cannot be told. Same value as `SMALLEST_SEEN_PIXELS` in
/// `models/src/detail/detail.rs`, which leaves out features of a model by the same rule.
pub const GONE_BELOW_PIXELS: f64 = 2.0;

/// A thing at least this wide on screen, in pixels, is drawn whole; between
/// [`GONE_BELOW_PIXELS`] and this it thins out pixel by pixel, so that a field of small
/// things fades with distance instead of ending at a line. Twice the size it is gone at:
/// over that doubling of distance the fade spans a clearly wider band than one row of
/// things.
pub const WHOLE_FROM_PIXELS: f64 = 4.0;

/// Chooses the level of detail of things by the rule the models were built for: each
/// rung of a model's chain takes over at the distance where what the rung before it adds
/// has shrunk to a couple of pixels (`models::LodChain::rung_from_metres`: 15, 30, 60,
/// 120, 240 and 480 m in the picture the models were worked out for). A larger picture, a narrower view, a larger copy of a
/// model or a higher `detail` pushes every change further off by the same share.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThingLevels {
  /// For a thing at scale 1: the size on screen of one of its meters, in pixels, below
  /// which each coarser level begins.
  begins_below_pixels: [f64; THING_LEVELS - 1],
}

impl ThingLevels {
  /// The `detail` at which each level takes over where the models were built for it to.
  pub const STOCK_DETAIL: f64 = 1.0;

  /// The levels at `detail`: 1 changes level where the models were built to change, 2
  /// keeps each level out to twice the distance, and so on. Not a number above zero counts
  /// as 1.
  #[must_use]
  pub fn new(detail: f64) -> Self {
    let detail = if detail.is_finite() && detail > 0.0 {
      detail
    } else {
      Self::STOCK_DETAIL
    };
    let modelled = ViewScale::new(
      MODELLED_PIXELS_TALL,
      MODELLED_FIELD_OF_VIEW_DEGREES.to_radians(),
    );
    Self {
      begins_below_pixels: std::array::from_fn(|coarser| {
        modelled.pixels(1.0, LodChain::rung_from_metres(coarser + 1) * detail)
      }),
    }
  }

  /// The level to draw a thing with, 0 the finest: `scale` is its size as a multiple of
  /// its model's, `distance_meters` how far its nearest part is, `view` the picture and
  /// `previous` the level it was last drawn with, which holds it steady near a change
  /// (`DetailChooser::by_size`).
  #[must_use]
  pub fn level(
    &self,
    scale: f64,
    distance_meters: f64,
    view: &ViewScale,
    previous: Option<usize>,
  ) -> usize {
    DetailChooser::by_size(
      scale,
      distance_meters,
      view,
      &self.begins_below_pixels,
      previous,
    )
  }

  /// The distance beyond which a thing `size_meters` wide is not drawn at all in `view`,
  /// in meters: where it is [`GONE_BELOW_PIXELS`] wide.
  #[must_use]
  pub fn gone_beyond(size_meters: f64, view: &ViewScale) -> f64 {
    // `pixels` at one meter is the picture's scale itself.
    size_meters * view.pixels(1.0, 1.0) / GONE_BELOW_PIXELS
  }
}

/// What to draw of a thing this frame: one level whole, or two levels sharing its pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelDraw {
  /// The level it is settling on, 0 the finest.
  pub level: u8,
  /// How much of that level shows, 0–1: 1 once it has settled.
  pub shown: f32,
  /// The level it is leaving, which shows on the rest of its pixels, while it changes.
  pub leaving: Option<u8>,
}

/// One thing's level of detail from frame to frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelFade {
  /// The level it is drawn with, or is changing to.
  level: u8,
  /// The level it is changing from.
  from: u8,
  /// How much of `level` shows, 0–1.
  shown: f32,
  /// The number of the frame it will next be drawn in if it stays in sight: one more than
  /// the frame it was last drawn in. 0 for never drawn; frames are numbered from 1.
  seen: u32,
}

impl Default for LevelFade {
  fn default() -> Self {
    Self {
      level: 0,
      from: 0,
      shown: 1.0,
      seen: 0,
    }
  }
}

impl LevelFade {
  /// The level it was last drawn with, if it was drawn in the frame before `frame`:
  /// what holds its level steady. A thing that was out of sight starts afresh.
  #[must_use]
  pub fn previous(&self, frame: u32) -> Option<usize> {
    (self.seen != 0 && self.seen == frame).then_some(usize::from(self.level))
  }

  /// Moves on by one frame of `seconds`, in which `chosen` is the level asked for and
  /// `frame` the frame's number (each one more than the last), and says what to draw. A
  /// thing drawn in the frame before changes level over [`LEVEL_FADE_SECONDS`]; one that
  /// was out of sight is at its level at once, since there is nothing on screen to change
  /// from.
  pub fn step(&mut self, chosen: u8, frame: u32, seconds: f64) -> LevelDraw {
    let was_seen = self.seen != 0 && self.seen == frame;

    if !was_seen {
      self.level = chosen;
      self.shown = 1.0;
    } else if chosen != self.level {
      // A change begun before the last one ended starts from what mostly showed.
      self.from = if self.shown >= 0.5 {
        self.level
      } else {
        self.from
      };
      self.level = chosen;
      self.shown = 0.0;
    }

    if self.shown < 1.0 {
      let step = crate::narrow(seconds / LEVEL_FADE_SECONDS);

      self.shown = (self.shown + step).min(1.0);
    }

    self.seen = frame.wrapping_add(1);

    LevelDraw {
      level: self.level,
      shown: self.shown,
      leaving: (self.shown < 1.0 && self.from != self.level).then_some(self.from),
    }
  }
}
