//! Every choice the command line can make, and the parser that reads them.

use std::path::PathBuf;
use std::str::FromStr;

use render::Camera;

use super::land_options::LandOptions;
use super::mode::Mode;
use super::sound_options::SoundOptions;
use super::view_kind::ViewKind;
use super::weather_options::WeatherOptions;
use crate::game_error::GameError;

/// The world read when `--world` is not given: the Meridian world this checkout builds with
/// `npm run build:world`. Same folder as `output` in `metadata/config/world.meridian.json`.
const DEFAULT_WORLD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../build/worlds/meridian");

/// Height of the camera above the ground when `--height` is not given, in meters: about ten
/// storeys, from where both the nearby ground and the horizon are in the picture.
const DEFAULT_HEIGHT_METERS: f64 = 30.0;

/// Tilt of the free camera when `--pitch` is not given, in degrees: a little below level, so
/// the ground fills more of the picture than the sky.
pub(crate) const DEFAULT_FLY_PITCH_DEGREES: f64 = -10.0;

/// Time of day when `--hour` is not given. Same value as the starting `hour` in daylight.js.
const DEFAULT_HOUR: f64 = 10.0;

/// The longest `--walk` and `--dive` each accept, in seconds: ten minutes, which crosses
/// the whole map at a run and is far more than any picture needs; a slip of the keyboard
/// then cannot hang a screenshot.
const LONGEST_WALK_SECONDS: f64 = 600.0;

/// The last hour `--hour` accepts; 24 is midnight again.
const HOURS_PER_DAY: f64 = 24.0;

/// The choices of one run.
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
  /// Which job to do.
  pub mode: Mode,
  /// The world folder to read.
  pub world: PathBuf,
  /// Where to stand, in tiles east and south of the map's corner. `None` is the world's first
  /// landmark.
  pub at: Option<(f64, f64)>,
  /// Which camera to start with. `None` is the mode's own: behind the avatar in the window,
  /// the free camera for a screenshot.
  pub view: Option<ViewKind>,
  /// Height of the free camera above the ground or the sea, in meters.
  pub height_meters: f64,
  /// Compass bearing of the view, in degrees: 0 north, 90 east. `None` is the view's own:
  /// north for the free camera, the browser version's starting angle behind the avatar.
  pub yaw_degrees: Option<f64>,
  /// Tilt of the view, in degrees, within `Camera::STEEPEST_PITCH_DEGREES` of level; negative
  /// looks down. `None` is the view's own.
  pub pitch_degrees: Option<f64>,
  /// How many tiles the view behind the avatar spans. `None` is the middle zoom.
  pub zoom_tiles: Option<f64>,
  /// For a screenshot of the avatar: how long it walks forward before the picture, in
  /// seconds.
  pub walk_seconds: f64,
  /// For a screenshot of the avatar: it runs instead of walking.
  pub run: bool,
  /// For a screenshot of the avatar: how long it holds the dive key after the walk, in
  /// seconds. Only an avatar that is afloat goes under.
  pub dive_seconds: f64,
  /// For a screenshot of the avatar: it takes off first.
  pub flying: bool,
  /// For a screenshot of the avatar: how far the camera is swung round it after the walk,
  /// in degrees; positive swings the camera clockwise seen from above.
  pub orbit_degrees: f64,
  /// Time of day, 0–24.
  pub hour: f64,
  /// The weather: what it starts as, whether it holds, and whether it is drawn.
  pub weather: WeatherOptions,
  /// Size of the picture, in pixels, each at least 1. `None` is the mode's own default.
  pub size: Option<(u32, u32)>,
  /// An ordinary window instead of borderless fullscreen.
  pub windowed: bool,
  /// Wait for the display before presenting each frame.
  pub vsync: bool,
  /// Stop by itself after this many frames, at least 1. `None` runs until told to stop.
  pub frames: Option<u32>,
  /// For a bench with no window: write one line per frame to this file.
  pub frame_log: Option<PathBuf>,
  /// Stop by itself after this many seconds, whether or not any frame was shown. `None` runs
  /// until told to stop. Only the window heeds it.
  pub seconds: Option<f64>,
  /// The refresh rate frame times are held to, in hertz, above 0. `None` is the monitor's
  /// own: that of the monitor the window is on, and the main display's for a bench with no
  /// window (`FrameTarget::choose`).
  pub target_hertz: Option<f64>,
  /// What stands on the land, and how finely.
  pub land: LandOptions,
  /// Whether to play sound, how loud, and where to write it.
  pub sound: SoundOptions,
  /// For a screenshot: draw the text on screen over the picture, as the window shows it.
  pub hud: bool,
}

/// The value that follows a flag, or an error saying what the flag expects.
pub(super) fn value_of(
  flag: &str,
  expected: &str,
  arguments: &mut impl Iterator<Item = String>,
) -> Result<String, GameError> {
  arguments.next().ok_or_else(|| {
    GameError::Argument(format!(
      "{flag} is followed by nothing, expected {expected}"
    ))
  })
}

/// Reads a flag's value as a finite number between `low` and `high`, both included.
pub(super) fn number_in(
  flag: &str,
  expected: &str,
  low: f64,
  high: f64,
  arguments: &mut impl Iterator<Item = String>,
) -> Result<f64, GameError> {
  let value = value_of(flag, expected, arguments)?;

  value
    .parse()
    .ok()
    .filter(|number: &f64| number.is_finite() && (low..=high).contains(number))
    .ok_or_else(|| GameError::Argument(format!("{flag} {value}, expected {expected}")))
}

/// Reads a flag's value as two parts joined by `separator`, such as `12.5,40` or `800x600`.
fn pair_of<T: FromStr>(
  flag: &str,
  expected: &str,
  separator: char,
  arguments: &mut impl Iterator<Item = String>,
) -> Result<(T, T), GameError> {
  let value = value_of(flag, expected, arguments)?;

  value
    .split_once(separator)
    .and_then(|(first, second)| Some((first.parse().ok()?, second.parse().ok()?)))
    .ok_or_else(|| GameError::Argument(format!("{flag} {value}, expected {expected}")))
}

impl Options {
  /// Reads the choices from the arguments after the program name.
  ///
  /// # Errors
  ///
  /// [`GameError::Argument`] naming the argument that was not understood and what it expects.
  pub fn from_arguments(mut arguments: impl Iterator<Item = String>) -> Result<Self, GameError> {
    let steepest = Camera::STEEPEST_PITCH_DEGREES;
    let mut options = Self {
      mode: Mode::Play,
      world: PathBuf::from(DEFAULT_WORLD),
      at: None,
      view: None,
      height_meters: DEFAULT_HEIGHT_METERS,
      yaw_degrees: None,
      pitch_degrees: None,
      zoom_tiles: None,
      walk_seconds: 0.0,
      run: false,
      dive_seconds: 0.0,
      flying: false,
      orbit_degrees: 0.0,
      hour: DEFAULT_HOUR,
      weather: WeatherOptions::default(),
      size: None,
      windowed: false,
      vsync: true,
      frames: None,
      frame_log: None,
      seconds: None,
      target_hertz: None,
      land: LandOptions::default(),
      sound: SoundOptions::default(),
      hud: false,
    };
    let mut screenshot = None;
    let mut bench = None;
    let mut in_window = false;
    let mut part_by_part = false;
    let mut help = false;

    while let Some(argument) = arguments.next() {
      let rest = &mut arguments;

      match argument.as_str() {
        "--help" | "-h" => help = true,
        "--screenshot" => {
          screenshot = Some(PathBuf::from(value_of("--screenshot", "a PNG path", rest)?));
        }
        "--bench" => bench = Some(PathBuf::from(value_of("--bench", "a route file", rest)?)),
        "--in-window" => in_window = true,
        "--pass-costs" => part_by_part = true,
        "--world" => options.world = PathBuf::from(value_of("--world", "a world folder", rest)?),
        "--at" => {
          let expected = "two numbers of tiles as X,Y";
          let (x, y): (f64, f64) = pair_of("--at", expected, ',', rest)?;

          if !(x.is_finite() && y.is_finite()) {
            return Err(GameError::Argument(format!(
              "--at {x},{y}, expected {expected}"
            )));
          }

          options.at = Some((x, y));
        }
        "--height" => {
          options.height_meters =
            number_in("--height", "a number of meters", f64::MIN, f64::MAX, rest)?;
        }
        "--yaw" => {
          options.yaw_degrees = Some(number_in(
            "--yaw",
            "a number of degrees",
            f64::MIN,
            f64::MAX,
            rest,
          )?);
        }
        "--pitch" => {
          options.pitch_degrees = Some(number_in(
            "--pitch",
            "degrees from -89 to 89",
            -steepest,
            steepest,
            rest,
          )?);
        }
        "--view" => {
          let expected = "third, first or fly";
          let value = value_of("--view", expected, rest)?;

          options.view =
            Some(ViewKind::named(&value).ok_or_else(|| {
              GameError::Argument(format!("--view {value}, expected {expected}"))
            })?);
        }
        "--zoom" => {
          options.zoom_tiles = Some(number_in(
            "--zoom",
            "a view width in tiles, above 0",
            f64::MIN_POSITIVE,
            f64::MAX,
            rest,
          )?);
        }
        "--walk" => {
          options.walk_seconds = number_in(
            "--walk",
            "a number of seconds, 0 or more",
            0.0,
            LONGEST_WALK_SECONDS,
            rest,
          )?;
        }
        "--run" => options.run = true,
        "--dive" => {
          options.dive_seconds = number_in(
            "--dive",
            "a number of seconds, 0 or more",
            0.0,
            LONGEST_WALK_SECONDS,
            rest,
          )?;
        }
        "--flying" => options.flying = true,
        "--orbit" => {
          options.orbit_degrees =
            number_in("--orbit", "a number of degrees", f64::MIN, f64::MAX, rest)?;
        }
        "--hour" => {
          options.hour = number_in("--hour", "an hour from 0 to 24", 0.0, HOURS_PER_DAY, rest)?;
        }
        "--size" => {
          let expected = "a size in pixels as WxH, each at least 1";
          let (width, height): (u32, u32) = pair_of("--size", expected, 'x', rest)?;

          if width == 0 || height == 0 {
            return Err(GameError::Argument(format!(
              "--size {width}x{height}, expected {expected}"
            )));
          }

          options.size = Some((width, height));
        }
        "--windowed" => options.windowed = true,
        "--hud" => options.hud = true,
        "--no-vsync" => options.vsync = false,
        "--frames" => {
          let expected = "a whole number of frames, at least 1";
          let value = value_of("--frames", expected, rest)?;

          options.frames = Some(value.parse().ok().filter(|frames| *frames > 0).ok_or_else(
            || GameError::Argument(format!("--frames {value}, expected {expected}")),
          )?);
        }
        "--frame-log" => {
          options.frame_log = Some(PathBuf::from(value_of(
            "--frame-log",
            "a file to write",
            rest,
          )?));
        }
        "--seconds" => {
          options.seconds = Some(number_in(
            "--seconds",
            "a number of seconds, 0 or more",
            0.0,
            f64::MAX,
            rest,
          )?);
        }
        "--target-hz" => {
          options.target_hertz = Some(number_in(
            "--target-hz",
            "a refresh rate in hertz, above 0",
            f64::MIN_POSITIVE,
            f64::MAX,
            rest,
          )?);
        }
        other => {
          if !options.land.take(other, rest)?
            && !options.sound.take(other, rest)?
            && !options.weather.take(other, rest)?
          {
            return Err(GameError::Argument(format!("{other} is not an option")));
          }
        }
      }
    }

    options.mode = match (help, screenshot, bench) {
      (true, _, _) => Mode::Help,
      (false, Some(_), Some(_)) => {
        return Err(GameError::Argument(
          "--screenshot and --bench together, expected one or the other".to_owned(),
        ));
      }
      (false, Some(output), None) => Mode::Screenshot(output),
      (false, None, Some(route)) => Mode::Bench {
        route,
        in_window,
        part_by_part,
      },
      (false, None, None) => Mode::Play,
    };

    // `--render-sound` is a job of its own, with no picture.
    if let Some(output) = options.sound.render_to.take() {
      options.mode = match options.mode {
        Mode::Play => Mode::RenderSound(output),
        Mode::Help => Mode::Help,
        _ => {
          return Err(GameError::Argument(
            "--render-sound with --screenshot or --bench, expected one job".to_owned(),
          ));
        }
      };
    }

    if in_window && !matches!(options.mode, Mode::Bench { .. } | Mode::Help) {
      return Err(GameError::Argument(
        "--in-window without --bench, expected a route to fly in the window".to_owned(),
      ));
    }

    if part_by_part && in_window {
      return Err(GameError::Argument(
        "--pass-costs with --in-window, expected a bench with no window".to_owned(),
      ));
    }

    // In a window a pass's GPU time arrives some frames after its frame, so there is no
    // line to put it on: the log is for the bench that waits for each frame.
    if options.frame_log.is_some()
      && !matches!(
        options.mode,
        Mode::Bench {
          in_window: false,
          ..
        } | Mode::Help
      )
    {
      return Err(GameError::Argument(
        "--frame-log without --bench or with --in-window, expected a bench with no window"
          .to_owned(),
      ));
    }

    Ok(options)
  }
}
