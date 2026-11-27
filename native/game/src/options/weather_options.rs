//! The choices about the weather.

use rules::weather::WeatherKind;

use super::options::{number_in, value_of};
use crate::game_error::GameError;

/// The longest `--weather-seconds` accepts, in seconds: an hour, two and a half days of the
/// game's 24-minute day and far more than the longest spell of weather
/// (`rules::weather::SPELL`); a slip of the keyboard then cannot hang a screenshot.
const LONGEST_WEATHER_SECONDS: f64 = 3600.0;

/// The choices about the weather.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherOptions {
  /// The kind the weather has settled to when the run begins (`--weather`).
  pub start: WeatherKind,
  /// The kind it is turning into as the run begins, if any (`--weather-then`): it eases
  /// there over the browser version's nine seconds, so a rainbow can be had as rain clears.
  pub then: Option<WeatherKind>,
  /// How long the weather has already run when the run begins, in seconds
  /// (`--weather-seconds`): lightning, shooting stars, the clouds' drift and a turn of the
  /// weather have had that long.
  pub seconds: f64,
  /// Whether the weather stays as it is (`--weather-hold`) instead of changing by itself
  /// when its spell runs out.
  pub hold: bool,
  /// Whether the weather is drawn at all (`--no-weather` says not): with it off the light
  /// and the haze are still the weather's, but no cloud, shadow of cloud, rain, snow, bolt,
  /// bow, aurora, shooting star or smoke is drawn and the ground stays dry, so a bench can
  /// measure what the drawing costs.
  pub drawn: bool,
}

impl Default for WeatherOptions {
  fn default() -> Self {
    Self {
      start: WeatherKind::Clear,
      then: None,
      seconds: 0.0,
      hold: false,
      drawn: true,
    }
  }
}

/// The kind of weather named by the value that follows `flag`.
fn kind_of(flag: &str, rest: &mut impl Iterator<Item = String>) -> Result<WeatherKind, GameError> {
  let names: Vec<&str> = WeatherKind::ALL.iter().map(|kind| kind.name()).collect();
  let expected = match names.split_last() {
    Some((last, first)) => format!("{} or {last}", first.join(", ")),
    None => String::new(),
  };
  let value = value_of(flag, &expected, rest)?;

  WeatherKind::ALL
    .into_iter()
    .find(|kind| kind.name() == value)
    .ok_or_else(|| GameError::Argument(format!("{flag} {value}, expected {expected}")))
}

impl WeatherOptions {
  /// Takes `flag` and its value if it is one of the weather's. Gives whether it was.
  ///
  /// # Errors
  ///
  /// [`GameError::Argument`] when the flag's value is not understood.
  pub(super) fn take(
    &mut self,
    flag: &str,
    rest: &mut impl Iterator<Item = String>,
  ) -> Result<bool, GameError> {
    match flag {
      "--weather" => self.start = kind_of(flag, rest)?,
      "--weather-then" => self.then = Some(kind_of(flag, rest)?),
      "--weather-seconds" => {
        self.seconds = number_in(
          flag,
          &format!("a number of seconds, 0 to {LONGEST_WEATHER_SECONDS}"),
          0.0,
          LONGEST_WEATHER_SECONDS,
          rest,
        )?;
      }
      "--weather-hold" => self.hold = true,
      "--no-weather" => self.drawn = false,
      _ => return Ok(false),
    }

    Ok(true)
  }
}
