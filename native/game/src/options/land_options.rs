//! The choices about what stands on the land.

use crate::detail_governor::DetailGovernor;
use crate::game_error::GameError;
use render::LEAST_RENDER_SCALE;

use super::mode::Mode;
use super::options::{number_in, value_of};

/// The triangle budget the window builds its models at when `--quality` does not say: twice
/// the stock one, so every model is drawn at about twice its triangles. Measured on an M3
/// Max at 3456 by 2234 on the town-on-foot bench route, with the picture at 0.85 of the
/// screen's size (`MOST_WINDOW_SCALE`): 3.81 M triangles a frame, a median frame of 11.4 ms
/// and 35 frames over 16.67 ms of 4509, against 2.75 M, 12.4 ms and 37 at the stock budget
/// and the whole screen. It costs about 1.3 GB more model memory on the GPU (3.3 GB against
/// 2.0 GB) and about 30% longer to build a town from cold (29 s against 23 s for a
/// screenshot).
const WINDOW_QUALITY: f64 = 2.0;

/// The triangle budget a screenshot and a bench build their models at when `--quality` does
/// not say: the stock one, so that their pictures and their times are the same every run.
const STOCK_QUALITY: f64 = 1.0;

/// The most `--quality` accepts: sixteen times the stock triangle budget, far past what
/// any machine draws at a steady rate, so that a slip of the keyboard cannot ask for
/// models that take minutes to build.
const MOST_QUALITY: f64 = 16.0;

/// How far off each level of detail of what stands on the land is kept.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DetailChoice {
  /// The mode's own: steered by frame time in the window, the stock detail for a
  /// screenshot and for a bench, whose frames must be the same every run.
  Own,
  /// This many times as far as the models were built for: 1 changes level where they were
  /// built to change, 2 at twice the distance (`render::ThingLevels::new`).
  Fixed(f64),
  /// Steered by frame time, to stay as high as a steady rate allows (`DetailGovernor`).
  Steady,
}

impl DetailChoice {
  /// The detail a run starts with: the fixed one, or the stock one.
  #[must_use]
  pub fn starting(self) -> f64 {
    match self {
      Self::Fixed(detail) => detail,
      Self::Own | Self::Steady => render::ThingLevels::STOCK_DETAIL,
    }
  }

  /// The governor that steers the detail of a run, if this choice has one: `in_window`
  /// says whether the run is the window's, whose own choice is to be steered.
  #[must_use]
  pub fn governor(self, in_window: bool) -> Option<DetailGovernor> {
    match self {
      Self::Steady => Some(DetailGovernor::new(
        render::ThingLevels::STOCK_DETAIL,
        DetailGovernor::MOST,
      )),
      Self::Own if in_window => Self::Steady.governor(in_window),
      Self::Own | Self::Fixed(_) => None,
    }
  }
}

/// The least `--detail` may fix: a quarter of the distance each level was built for, under
/// the least the window's own steering falls to (`DetailGovernor::LEAST`), so a bench can
/// still measure what giving up that much would buy.
const LEAST_ASKED_DETAIL: f64 = 0.25;

/// The coarsest level `--level` names: 0 is the finest of a model's four.
const COARSEST_LEVEL: f64 = 3.0;

/// The choices about what stands on the land.
#[derive(Debug, Clone, PartialEq)]
pub struct LandOptions {
  /// How generous the models are built: 1 is the stock triangle budget, 2 about twice the
  /// triangles (`models::Detail::quality`). `None` is the mode's own: [`WINDOW_QUALITY`] in
  /// the window, [`STOCK_QUALITY`] for a screenshot and a bench, whose pictures and times
  /// must be the same every run.
  pub quality: Option<f64>,
  /// How far off each level of detail is kept.
  pub detail: DetailChoice,
  /// Leave everything that stands on the land out and draw the bare ground: what the
  /// things cost is the difference between a bench with this and one without.
  pub bare: bool,
  /// Leave the grass, the flowers and the crops out and keep everything else: what they
  /// cost is the difference between a bench with this and one without.
  pub no_grass: bool,
  /// For a screenshot: the catalog name of one model to look at alone, such as
  /// `prop/broadleaf_a`, stood where `--at` says.
  pub model: Option<String>,
  /// With `model`: the level of detail to draw it at, 0 the finest. `None` chooses by its
  /// size on screen, as in the game.
  pub level: Option<u8>,
  /// With `model`: how far it is turned on its turntable, in degrees, clockwise seen from
  /// above.
  pub turn_degrees: f64,
  /// For a screenshot: the name of a landmark to stand before and look at, or `list` to
  /// print every landmark's name and how it was fitted to its ground and draw nothing.
  pub landmark: Option<String>,
  /// For a screenshot with `landmark` a cave or ruins: look round the first level of the
  /// dungeon under it, and its vermin, instead of the landmark itself.
  pub below: bool,
  /// What share of the screen's size along each side the picture is drawn at, before it is
  /// brought up to it (`Scene::set_render_scale`). `None` is the mode's own: the whole
  /// screen for a screenshot and a bench, and in the window at most 0.85 of it, or as much
  /// as a 4K panel shows if that is less (`fitted_render_scale`).
  pub render_scale: Option<f64>,
}

impl Default for LandOptions {
  fn default() -> Self {
    Self {
      quality: None,
      detail: DetailChoice::Own,
      bare: false,
      no_grass: false,
      model: None,
      level: None,
      turn_degrees: 0.0,
      landmark: None,
      below: false,
      render_scale: None,
    }
  }
}

impl LandOptions {
  /// The triangle budget the models are built at in a run of `mode`: the one `--quality`
  /// asked for, or the mode's own, [`WINDOW_QUALITY`] in the window and [`STOCK_QUALITY`]
  /// for a screenshot, a bench and the sound rendered with no picture.
  #[must_use]
  pub fn quality_in(&self, mode: &Mode) -> f64 {
    self.quality.unwrap_or(match mode {
      Mode::Play => WINDOW_QUALITY,
      Mode::Screenshot(_) | Mode::Bench { .. } | Mode::RenderSound(_) | Mode::Help => STOCK_QUALITY,
    })
  }

  /// Reads `flag` and its value from `rest` if it is one of these choices, and says
  /// whether it was.
  ///
  /// # Errors
  ///
  /// [`GameError::Argument`] when the flag is one of these and its value is not what it
  /// expects.
  pub(super) fn take(
    &mut self,
    flag: &str,
    rest: &mut impl Iterator<Item = String>,
  ) -> Result<bool, GameError> {
    match flag {
      "--quality" => {
        self.quality = Some(number_in(
          "--quality",
          "a triangle budget above 0 and at most 16, 1 being the stock one",
          f64::MIN_POSITIVE,
          MOST_QUALITY,
          rest,
        )?);
      }
      "--detail" => {
        let expected = "auto, or how many times as far each level of detail is kept, from 0.25 \
                        to 4";
        let value = value_of("--detail", expected, rest)?;

        self.detail = if value == "auto" {
          DetailChoice::Steady
        } else {
          DetailChoice::Fixed(
            value
              .parse()
              .ok()
              .filter(|detail: &f64| (LEAST_ASKED_DETAIL..=DetailGovernor::MOST).contains(detail))
              .ok_or_else(|| {
                GameError::Argument(format!("--detail {value}, expected {expected}"))
              })?,
          )
        };
      }
      "--render-scale" => {
        self.render_scale = Some(number_in(
          "--render-scale",
          "the share of the screen's size the picture is drawn at, from 0.33 to 1",
          LEAST_RENDER_SCALE,
          1.0,
          rest,
        )?);
      }
      "--bare" => self.bare = true,
      "--below" => self.below = true,
      "--no-grass" => self.no_grass = true,
      "--model" => {
        self.model = Some(value_of(
          "--model",
          "a model's catalog name, such as prop/broadleaf_a",
          rest,
        )?);
      }
      "--level" => {
        let level = number_in(
          "--level",
          "a level of detail: 0 (near), 1, 2 or 3 (horizon)",
          0.0,
          COARSEST_LEVEL,
          rest,
        )?;

        if level.fract() != 0.0 {
          return Err(GameError::Argument(format!(
            "--level {level}, expected a whole level of detail: 0, 1, 2 or 3"
          )));
        }

        // 0, 1, 2 or 3 exactly.
        self.level = [0.0, 1.0, 2.0, 3.0]
          .iter()
          .position(|whole| *whole == level)
          .and_then(|level| u8::try_from(level).ok());
      }
      "--landmark" => {
        self.landmark = Some(value_of(
          "--landmark",
          "a landmark's name, such as Eldford, or list",
          rest,
        )?);
      }
      "--turn" => {
        self.turn_degrees = number_in("--turn", "an angle in degrees", -f64::MAX, f64::MAX, rest)?;
      }
      _ => return Ok(false),
    }

    Ok(true)
  }
}
