//! How long each part of the life step took, in milliseconds.

use std::fmt::Write as _;

/// How long each part of [`super::LifeRun::step`] took, in milliseconds, in the order the
/// parts ran.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LifeTimes {
  /// The animals of the open country.
  pub wild: f64,
  /// The travellers on the roads.
  pub road: f64,
  /// The people at their work out of doors.
  pub work: f64,
  /// The townsfolk and yard animals.
  pub towns: f64,
  /// The households.
  pub homes: f64,
  /// The guests at an inn's tables.
  pub guests: f64,
  /// The ships.
  pub sea: f64,
  /// Every figure's gait.
  pub gaits: f64,
  /// The rings fish, rain and ships leave on the water.
  pub water: f64,
}

impl LifeTimes {
  /// The whole of the step, in milliseconds.
  #[must_use]
  pub fn total(&self) -> f64 {
    self.wild
      + self.road
      + self.work
      + self.towns
      + self.homes
      + self.guests
      + self.sea
      + self.gaits
      + self.water
  }

  /// The parts in one line, each named with its time in milliseconds, for a long frame's
  /// log: `wild 0.1 road 0.0 work 0.2 towns 120.4 homes 3.1 sea 0.0 gaits 0.4 water 0.0`.
  #[must_use]
  pub fn line(&self) -> String {
    let mut text = String::new();

    for (name, milliseconds) in [
      ("wild", self.wild),
      ("road", self.road),
      ("work", self.work),
      ("towns", self.towns),
      ("homes", self.homes),
      ("guests", self.guests),
      ("sea", self.sea),
      ("gaits", self.gaits),
      ("water", self.water),
    ] {
      let _ = write!(text, " {name} {milliseconds:.1}");
    }

    text.trim_start().to_owned()
  }
}
