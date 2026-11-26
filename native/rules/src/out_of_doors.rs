//! Who is out at their work in the open world: until the lamps are lit so far, and while
//! the rain holds off. Mirrors `renderer/out-of-doors.js`.

use crate::weather::outlook::fair_enough_to_be_out;

/// Someone who works out of doors, by when they go in as the lamps are lit. The glow is
/// `models::lamp_glow::lamp_glow`: 0 by day to 1.6 at night.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outdoors {
  /// A village's farmhands, who leave the fields as the lamps are first lit.
  Farmhands,
  /// The gulls on a pier's posts, who leave a little after.
  Gulls,
  /// The angler, the miller and the lighthouse keeper, who stay at their posts until it
  /// is well dark.
  Posts,
}

impl Outdoors {
  /// The glow of the lamps at which they go in. Same values as `FARMHANDS_UNTIL`,
  /// `GULLS_UNTIL` and `POSTS_UNTIL` in out-of-doors.js.
  pub fn until(self) -> f64 {
    match self {
      Self::Farmhands => 0.5,
      Self::Gulls => 0.6,
      Self::Posts => 1.1,
    }
  }

  /// Says whether they are out now: true while the lamps glow less than their
  /// [`Outdoors::until`] and less is falling than drives people in. `lamp` is how
  /// brightly the lamps glow and `fall` how hard rain or snow is falling, 0–1.
  pub fn out(self, lamp: f64, fall: f64) -> bool {
    lamp < self.until() && fair_enough_to_be_out(fall)
  }
}
