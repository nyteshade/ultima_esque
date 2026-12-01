//! The text on screen: the readout, the help line and the window's own steadiness.

use render::{PanelCorner, PanelStyle, TextPanel};
use rules::hud::{HudAvatar, HudLandmark, HudScene, HudText};
use rules::whereabouts::whereabouts;
use world::{World, WorldSampler};

use super::help_text::HELP_TEXT;
use super::hud_facts::HudFacts;
use super::way_down::WaysDown;
use crate::game_error::GameError;

/// What the readout says is underfoot out on the sea ice. Same text as the
/// `ground: here.onIce ? 'sea ice'` that main.js tells its HUD.
const SEA_ICE_GROUND: &str = "sea ice";

/// What separates the readout's lines in the text `HudText` writes. Same character as the
/// `join('\n')` of hud-text.js.
const LINE_BREAK: char = '\n';

/// How the readout's line of the frame's time begins: the way down is said after it.
const FRAME_LINE: &str = "frame    ";

/// The most frames [`GameHud::write_now`] gives the rule before it writes: enough to fill
/// its 200 ms with frames of 2 µs, far shorter than any GPU draws a picture in, so a real
/// frame always writes and a length of next to nothing cannot keep the loop going.
const MOST_FRAMES_FED: u32 = 100_000;

/// The program's text on screen, as the browser version's page shows its own: the
/// readout in the top-left corner, rewritten five times a second by the one rule both
/// versions follow (`rules::hud::HudText`), and the help line in the bottom-left. Over
/// them, in the top-right, what the window measures of its own steadiness (`FrameMeter`),
/// which the browser version has no measure of. H hides all of it and brings it back, as
/// it does in the browser version.
#[derive(Debug, Clone, PartialEq)]
pub struct GameHud {
  /// The rule that writes the readout.
  text: HudText,
  /// The readout's lines as last written. Empty until the first write.
  readout: Vec<String>,
  /// The window's steadiness, once it has been measured.
  steadiness: Option<String>,
  /// Whether the player has hidden the text.
  hidden: bool,
  /// Where the ways down into a dungeon are, for the readout's line naming the nearest.
  ways_down: WaysDown,
}

impl GameHud {
  /// The text for `world`, drawn by the graphics API named `backend` (`Gpu::backend_name`).
  #[must_use]
  pub fn new(world: &World, backend: &str) -> Self {
    let manifest = &world.manifest;
    let landmarks = manifest
      .landmarks
      .iter()
      .map(|landmark| HudLandmark {
        name: landmark.name.clone(),
        x: landmark.x,
        y: landmark.y,
      })
      .collect();

    Self {
      text: HudText::new(
        f64::from(manifest.width_tiles),
        f64::from(manifest.height_tiles),
        landmarks,
        backend,
      ),
      readout: Vec::new(),
      steadiness: None,
      hidden: false,
      ways_down: WaysDown::of(world),
    }
  }

  /// Takes one frame `frame_ms` milliseconds long of whoever `facts` describes, with the
  /// weather called `weather`, at `hour` of the day, with `prompt` to show (the gate's
  /// notice, or nothing), and rewrites the readout when it is due. Returns whether it was
  /// rewritten, and so whether the panels need showing again.
  ///
  /// # Errors
  ///
  /// [`GameError::World`] when the world's grids are not square, or [`GameError::Rules`]
  /// when there is no terrain to read where `facts` say (a place that is not a number).
  pub fn frame(
    &mut self,
    world: &World,
    frame_ms: f64,
    facts: &HudFacts,
    weather: &str,
    hour: f64,
    prompt: &str,
  ) -> Result<bool, GameError> {
    self.frames(world, frame_ms, 1, facts, weather, hour, prompt)
  }

  /// Takes up to `most` frames of `frame_ms` milliseconds each, as [`GameHud::frame`]
  /// takes one, stopping at the first that rewrites the readout. Returns whether one did.
  #[expect(
    clippy::too_many_arguments,
    reason = "the readout's own inputs, as HudText::update takes them, and how many frames"
  )]
  fn frames(
    &mut self,
    world: &World,
    frame_ms: f64,
    most: u32,
    facts: &HudFacts,
    weather: &str,
    hour: f64,
    prompt: &str,
  ) -> Result<bool, GameError> {
    let sampler = WorldSampler::new(world)?;
    let here = whereabouts(
      &world.manifest,
      &sampler,
      facts.x_tiles,
      facts.y_tiles,
      facts.altitude_meters,
    )?;
    let avatar = HudAvatar {
      x: facts.x_tiles,
      y: facts.y_tiles,
      speed: facts.speed_tiles,
      flying: facts.flying,
      submerged: facts.submerged,
      swimming: facts.swimming,
      notice: facts.notice,
    };
    let scene = HudScene {
      prompt,
      indoors: facts.room.as_deref().unwrap_or(""),
      weather,
      hour,
      ground: here.on_ice.then_some(SEA_ICE_GROUND),
    };

    for _ in 0..most {
      let written = self
        .text
        .update(frame_ms, &avatar, facts.view_width_tiles, &scene, || {
          here.terrain.to_owned()
        });

      if let Some(text) = written {
        self.readout = text.split(LINE_BREAK).map(str::to_owned).collect();

        // Out of doors, the nearest way down follows the frame's line, before any notice.
        if facts.room.is_none()
          && let Some(line) = self
            .ways_down
            .line(facts.x_tiles, facts.y_tiles, facts.at_mouth)
          && let Some(frame) = self
            .readout
            .iter()
            .position(|written| written.starts_with(FRAME_LINE))
        {
          self.readout.insert(frame + 1, line);
        }

        return Ok(true);
      }
    }

    Ok(false)
  }

  /// Writes the readout at once for a picture taken with no window, whose one frame took
  /// `frame_ms` milliseconds: the rule is given frames of that length until it writes, as
  /// a run of such frames would, so its smoothed frame time is that length. Nothing is
  /// written for a length that is not a number above zero, or so short that more than
  /// [`MOST_FRAMES_FED`] of them would not fill the rule's `rules::hud::WRITE_EVERY_MS`.
  ///
  /// # Errors
  ///
  /// As [`GameHud::frame`].
  pub fn write_now(
    &mut self,
    world: &World,
    frame_ms: f64,
    facts: &HudFacts,
    weather: &str,
    hour: f64,
    prompt: &str,
  ) -> Result<(), GameError> {
    if frame_ms.is_finite() && frame_ms > 0.0 {
      self.frames(
        world,
        frame_ms,
        MOST_FRAMES_FED,
        facts,
        weather,
        hour,
        prompt,
      )?;
    }

    Ok(())
  }

  /// Sets what the window has measured of its own steadiness, shown in the top-right.
  pub fn set_steadiness(&mut self, line: String) {
    self.steadiness = Some(line);
  }

  /// Hides the text if it is shown, and shows it if it is hidden.
  pub fn toggle(&mut self) {
    self.hidden = !self.hidden;
  }

  /// The readout's lines as last written: empty before the first write.
  #[must_use]
  pub fn readout(&self) -> &[String] {
    &self.readout
  }

  /// The panels to show: none while hidden, else the readout once written, the help line
  /// and the steadiness once measured.
  #[must_use]
  pub fn panels(&self) -> Vec<TextPanel> {
    if self.hidden {
      return Vec::new();
    }

    let mut panels = vec![
      TextPanel {
        lines: self.readout.clone(),
        corner: PanelCorner::TopLeft,
        style: PanelStyle::Readout,
      },
      TextPanel {
        lines: vec![HELP_TEXT.to_owned()],
        corner: PanelCorner::BottomLeft,
        style: PanelStyle::Help,
      },
    ];

    panels.extend(self.steadiness.iter().map(|line| TextPanel {
      lines: vec![line.clone()],
      corner: PanelCorner::TopRight,
      style: PanelStyle::Readout,
    }));

    panels
  }
}
