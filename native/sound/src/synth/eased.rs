//! A value that eases toward whatever it was last told, as a Web Audio `AudioParam` does
//! under `setTargetAtTime`.

use rules::audio::eased_toward;

/// A value easing toward a target: Web Audio's `setTargetAtTime`, called afresh each
/// time the target is told. The curve is the rules' [`eased_toward`], measured from where
/// the value stood when the target was last told, which is what Web Audio does when a new
/// `setTargetAtTime` takes over from one still under way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eased {
  /// The value when the target was last told.
  from: f64,
  /// The value being approached.
  target: f64,
  /// How long ago the target was told, in seconds.
  since: f64,
  /// How long the gap takes to close to 1/e of itself, in seconds.
  time_constant: f64,
  /// The value now.
  now: f64,
}

impl Eased {
  /// A value at rest at `value`, which will ease by `time_constant` seconds.
  #[must_use]
  pub fn at(value: f64, time_constant: f64) -> Self {
    Self {
      from: value,
      target: value,
      since: 0.0,
      time_constant,
      now: value,
    }
  }

  /// Sets off toward `target` from where the value stands now.
  pub fn toward(&mut self, target: f64) {
    self.from = self.now;
    self.target = target;
    self.since = 0.0;
  }

  /// The value now.
  #[must_use]
  pub fn now(&self) -> f64 {
    self.now
  }

  /// Moves on by `seconds` and gives the value then.
  pub fn advance(&mut self, seconds: f64) -> f64 {
    self.since += seconds;

    // At rest on its target the curve is the target itself (`target + 0 * e^...`), and
    // working out the power of e for nothing costs a mixer a call a sample.
    if self.from.to_bits() == self.target.to_bits() {
      self.now = self.target;

      return self.now;
    }

    self.now = eased_toward(self.from, self.target, self.since, self.time_constant);

    self.now
  }
}
