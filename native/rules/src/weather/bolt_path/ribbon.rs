//! One ribbon of a bolt: a line of points from a start downward, wandering sideways.

/// How many kinks a bolt has between cloud and ground. Same value as `KINKS` in
/// bolt-path.js.
pub const KINKS: u32 = 14;

/// How many points a ribbon passes through: its start and one for each of the [`KINKS`].
pub const BOLT_POINTS: usize = 15;

/// How much of its thickness a ribbon has lost by its lower end. Same value as `TAPER`.
const TAPER: f64 = 0.6;

/// The widest a kink throws the path sideways, either way, as a share of the ribbon's
/// fall. Same value as `KINK_REACH`.
const KINK_REACH: f64 = 0.09;

/// The middle of a draw from 0 up to 1, taken off to make it a draw either way. Same
/// value as the `0.5` in `random() - 0.5`.
pub(super) const HALF: f64 = 0.5;

/// One point a ribbon passes through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltPoint {
  /// Meters across the view from the bolt's middle.
  pub across: f64,
  /// Meters above the bolt's foot.
  pub height: f64,
  /// Half the ribbon's thickness there, in meters.
  pub half: f64,
}

/// Lays one ribbon from a start point downward, wandering sideways as it goes: it starts
/// `x` meters across the view and `y` meters up, falls `drop` meters, is `width` meters
/// thick at the top (half its thickness) and drifts `lean` meters sideways over its fall.
/// `random` is drawn from once for each point, the last included, as `lay` does.
pub(super) fn lay(
  random: &mut impl FnMut() -> f64,
  x: f64,
  y: f64,
  drop: f64,
  width: f64,
  lean: f64,
) -> [BoltPoint; BOLT_POINTS] {
  let kinks = f64::from(KINKS);
  let mut at = x;
  // Which point is being laid, as the number the JavaScript counts it by.
  let mut i = 0.0;

  std::array::from_fn(|_| {
    let down = i / kinks;
    let point = BoltPoint {
      across: at,
      height: y - drop * down,
      half: width * (1.0 - TAPER * down),
    };

    at += (random() - HALF) * drop * KINK_REACH + lean / kinks;
    i += 1.0;

    point
  })
}
