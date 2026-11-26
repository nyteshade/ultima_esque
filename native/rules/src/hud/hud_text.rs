//! What the on-screen readout says. Mirrors `renderer/hud-text.js`.

use world::js_number::{hypot, number_text, round, to_fixed};
use world::wrap::{nearest_wrapped_delta, wrap_coord};

/// How often the readout is rewritten, in milliseconds of frame time. Same value as
/// `WRITE_EVERY_MS` in hud-text.js.
pub const WRITE_EVERY_MS: f64 = 200.0;

/// How much of each new frame's time goes into the smoothed frame time. Same value as
/// `SMOOTHING`.
const SMOOTHING: f64 = 0.05;

/// A landmark nearer than this, in tiles, is where the avatar is. Same value as
/// `AT_WITHIN_TILES`.
const AT_WITHIN_TILES: f64 = 4.0;

/// Minutes in an hour, and milliseconds in a second.
const MINUTES: f64 = 60.0;
/// See [`MINUTES`].
const MILLISECONDS: f64 = 1000.0;

/// A landmark the readout can name: what it is called and where it stands, in tiles.
#[derive(Debug, Clone, PartialEq)]
pub struct HudLandmark {
  /// What it is called.
  pub name: String,
  /// Across the map, in tiles.
  pub x: f64,
  /// Down the map, in tiles.
  pub y: f64,
}

/// What the readout is told about the avatar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudAvatar<'a> {
  /// Across the map, in tiles.
  pub x: f64,
  /// Down the map, in tiles.
  pub y: f64,
  /// How fast it is moving, in tiles a second.
  pub speed: f64,
  /// True in the air.
  pub flying: bool,
  /// True under the sea.
  pub submerged: bool,
  /// True in the water.
  pub swimming: bool,
  /// Something the avatar's movement has to say, or an empty string.
  pub notice: &'a str,
}

/// What the readout is told about the scene. Mirrors the `HudScene` typedef.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudScene<'a> {
  /// A hint to show, or an empty string.
  pub prompt: &'a str,
  /// The room the avatar is in, or an empty string outdoors.
  pub indoors: &'a str,
  /// What the weather is doing.
  pub weather: &'a str,
  /// The hour of the day, 0–24.
  pub hour: f64,
  /// What is underfoot where that is not the terrain on the map, as on sea ice.
  pub ground: Option<&'a str>,
}

/// The time as a clock shows it, `07:05`, from the hour of the day, 0–24.
pub fn clock_text(hour: f64) -> String {
  let minutes = (hour * MINUTES).floor();

  format!(
    "{:0>2}:{:0>2}",
    number_text((minutes / MINUTES).floor()),
    number_text(minutes % MINUTES)
  )
}

/// How the avatar is getting about, in a word or two.
pub fn mode_text(flying: bool, submerged: bool, swimming: bool) -> &'static str {
  if flying {
    "flying"
  } else if submerged {
    "underwater"
  } else if swimming {
    "swimming"
  } else {
    "on foot"
  }
}

/// The on-screen readout: place, position, terrain, speed, zoom and frame time. It is
/// rewritten five times a second, not every frame. Mirrors `createHudText`.
#[derive(Debug, Clone, PartialEq)]
pub struct HudText {
  /// The world's width, in tiles.
  width_tiles: f64,
  /// The world's height, in tiles.
  height_tiles: f64,
  /// The world's landmarks.
  landmarks: Vec<HudLandmark>,
  /// Name of the graphics backend in use.
  backend: String,
  /// The smoothed frame time, in milliseconds.
  smoothed: f64,
  /// Frame time since the readout was last written, in milliseconds.
  since_write: f64,
}

impl HudText {
  /// A readout for a world `width_tiles` by `height_tiles` with these landmarks, drawn
  /// by the named graphics backend.
  pub fn new(
    width_tiles: f64,
    height_tiles: f64,
    landmarks: Vec<HudLandmark>,
    backend: &str,
  ) -> Self {
    Self {
      width_tiles,
      height_tiles,
      landmarks,
      backend: backend.to_owned(),
      smoothed: 0.0,
      since_write: 0.0,
    }
  }

  /// The smoothed frame time, in milliseconds.
  pub fn frame_ms(&self) -> f64 {
    self.smoothed
  }

  /// Takes one frame, `frame_ms` milliseconds long, and gives the new text of the
  /// readout, or `None` in a frame that leaves it as it is: one between writes, or one
  /// whose length is not a finite number of zero or more. `view_width_tiles` is how
  /// many tiles the view spans, and `terrain` names the terrain where the avatar is; it
  /// is only asked when the readout is written out of doors with nothing else underfoot.
  pub fn update(
    &mut self,
    frame_ms: f64,
    avatar: &HudAvatar<'_>,
    view_width_tiles: f64,
    scene: &HudScene<'_>,
    terrain: impl FnOnce() -> String,
  ) -> Option<String> {
    // A length that is not a finite number, or is below zero, is no measurement: it is
    // left out, so it cannot stick in the smoothed time or stop the clock that says when
    // to write. (A step of the world takes such a frame as one of no length,
    // `frame_step::frame_length`; a long frame is a true measurement here and is not cut
    // short as a step is.)
    if !frame_ms.is_finite() || frame_ms < 0.0 {
      return None;
    }

    self.smoothed = if self.smoothed == 0.0 {
      frame_ms
    } else {
      self.smoothed + (frame_ms - self.smoothed) * SMOOTHING
    };
    self.since_write += frame_ms;

    if self.since_write < WRITE_EVERY_MS {
      return None;
    }

    self.since_write = 0.0;

    let near = self.nearest(avatar);
    let mut lines: Vec<String> = Vec::new();

    if !scene.indoors.is_empty() {
      lines.extend(near.map(|(name, _)| name.to_owned()));
      lines.push(format!("inside   {}", scene.indoors));
    } else {
      // A world with no landmarks has no place to name: the line is left out.
      lines.extend(near.map(|(name, distance)| {
        if distance < AT_WITHIN_TILES {
          name.to_owned()
        } else {
          format!("{name} is {} tiles away", number_text(round(distance)))
        }
      }));

      let tile_x = to_fixed(wrap_coord(avatar.x, self.width_tiles), 1);
      let tile_y = to_fixed(wrap_coord(avatar.y, self.height_tiles), 1);
      let ground = scene.ground.map_or_else(terrain, str::to_owned);
      let mode = mode_text(avatar.flying, avatar.submerged, avatar.swimming);
      let notice = if avatar.notice.is_empty() {
        String::new()
      } else {
        format!(" · {}", avatar.notice)
      };

      lines.extend([
        format!("tile     {tile_x}, {tile_y}"),
        format!("terrain  {ground}"),
        format!("speed    {} tiles/s", to_fixed(avatar.speed, 1)),
        format!("mode     {mode}{notice}"),
        format!("view     {} tiles wide", to_fixed(view_width_tiles, 0)),
        format!("weather  {}", scene.weather),
        format!("time     {}", clock_text(scene.hour)),
      ]);
    }

    lines.push(format!(
      "frame    {} ms ({} fps) · {}",
      to_fixed(self.smoothed, 1),
      to_fixed(MILLISECONDS / self.smoothed, 0),
      self.backend
    ));

    if !scene.prompt.is_empty() {
      lines.push(String::new());
      lines.push(scene.prompt.to_owned());
    }

    Some(lines.join("\n"))
  }

  /// The landmark nearest the avatar by the shortest way round the world, with how far
  /// off it is, in tiles: the first of them where several are as near. `None` in a world
  /// with no landmarks.
  fn nearest(&self, avatar: &HudAvatar<'_>) -> Option<(&str, f64)> {
    let mut near: Option<(&str, f64)> = None;

    for landmark in &self.landmarks {
      let distance = hypot(
        nearest_wrapped_delta(landmark.x, avatar.x, self.width_tiles),
        nearest_wrapped_delta(landmark.y, avatar.y, self.height_tiles),
      );

      if near.is_none_or(|(_, least)| distance < least) {
        near = Some((landmark.name.as_str(), distance));
      }
    }

    near
  }
}
