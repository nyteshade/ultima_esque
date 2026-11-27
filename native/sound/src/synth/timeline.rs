//! A value that follows a short, fixed list of set values and ramps, as a Web Audio
//! `AudioParam` does when it is given them ahead of time.

use rules::audio::{exponential_ramp, linear_ramp};

/// The most points a timeline holds: the most any sound of the soundscape is given (a
/// call's tone and a roll of thunder each have a set value, a rise and a fall).
pub const MOST_POINTS: usize = 3;

/// How a value comes to a point from the point before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approach {
  /// It jumps there at the point's time: `setValueAtTime`.
  Set,
  /// It moves there in a straight line: `linearRampToValueAtTime`.
  Linear,
  /// It moves there by equal ratios in equal times: `exponentialRampToValueAtTime`.
  Exponential,
}

/// One point of a timeline: a value, the time it is reached, and how.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
  /// When the value is reached, in seconds from the timeline's start.
  time: f64,
  /// The value.
  value: f64,
  /// How it is come to.
  approach: Approach,
}

/// A value over time, from a list of up to [`MOST_POINTS`] points kept in order of time.
/// Between two points the value follows the later point's approach, by the rules'
/// [`linear_ramp`] and [`exponential_ramp`] (which are the Web Audio specification's
/// curves); after the last it holds. A timeline starts with a set value, before which it
/// holds that value too: nothing in the soundscape is heard before its first point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timeline {
  /// The points; only the first `count` are used.
  points: [Point; MOST_POINTS],
  /// How many points there are, 1 to [`MOST_POINTS`].
  count: usize,
}

impl Timeline {
  /// A timeline that is `value` from `time` seconds on.
  #[must_use]
  pub fn starting(time: f64, value: f64) -> Self {
    let point = Point {
      time,
      value,
      approach: Approach::Set,
    };

    Self {
      points: [point; MOST_POINTS],
      count: 1,
    }
  }

  /// The same timeline, then come to `value` at `time` seconds by `approach`. A point past
  /// [`MOST_POINTS`], or earlier than the last, is left out: no caller makes one, and a
  /// timeline that went back in time would have no one value at a moment.
  #[must_use]
  pub fn then(mut self, approach: Approach, value: f64, time: f64) -> Self {
    let last_time = self
      .used()
      .last()
      .map_or(f64::NEG_INFINITY, |last| last.time);

    if time >= last_time
      && let Some(slot) = self.points.get_mut(self.count)
    {
      *slot = Point {
        time,
        value,
        approach,
      };
      self.count += 1;
    }

    self
  }

  /// The points in use.
  fn used(&self) -> &[Point] {
    self.points.get(..self.count).unwrap_or(&self.points)
  }

  /// When the timeline starts, in seconds.
  #[must_use]
  pub fn start(&self) -> f64 {
    self.points[0].time
  }

  /// The largest value any point has: how loud a gain timeline gets.
  #[must_use]
  pub fn peak(&self) -> f64 {
    self
      .used()
      .iter()
      .map(|point| point.value)
      .fold(f64::NEG_INFINITY, f64::max)
  }

  /// The value at `time` seconds.
  #[must_use]
  pub fn value_at(&self, time: f64) -> f64 {
    let points = self.used();
    // The last point at or before `time`; the first if `time` is before them all.
    let reached = points
      .iter()
      .rposition(|point| point.time <= time)
      .unwrap_or(0);
    let from = points.get(reached).copied().unwrap_or(self.points[0]);

    match points.get(reached + 1) {
      Some(next) if time >= from.time && next.time > from.time => {
        let share = (time - from.time) / (next.time - from.time);

        match next.approach {
          Approach::Set => from.value,
          Approach::Linear => linear_ramp(from.value, next.value, share),
          Approach::Exponential => exponential_ramp(from.value, next.value, share),
        }
      }
      _ => from.value,
    }
  }
}
