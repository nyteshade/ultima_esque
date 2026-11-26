//! The way back out of nested places. Mirrors `createTrail` in
//! `renderer/place-rule.js`.

/// How far in front of the door it left by the avatar is put on coming back out of a
/// place, in meters toward +z, so it does not stand on the spot that would take it
/// straight back in. Same value as `BACK_FROM_DOOR` in place-rule.js.
pub const BACK_FROM_DOOR: f64 = 0.6;

/// Where coming back out of a place puts the avatar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WayBack<P> {
  /// The place it goes back out to.
  pub place: P,
  /// Where it is put there, along x, in meters.
  pub x: f64,
  /// Where it is put there, along z, in meters: a step in front of the door.
  pub z: f64,
}

/// The places the avatar has walked through to get where it is, outermost first, with
/// where it stood in each. Places nest: a town holds houses, a dungeon holds deeper
/// levels. Going in remembers where the avatar stood, so coming back out puts it at the
/// same door. `P` is however the caller names a place.
#[derive(Debug, Clone, PartialEq)]
pub struct Trail<P> {
  /// Each place left for a deeper one, with where the avatar stood there, in meters.
  steps: Vec<(P, f64, f64)>,
}

impl<P> Default for Trail<P> {
  fn default() -> Self {
    Self { steps: Vec::new() }
  }
}

impl<P> Trail<P> {
  /// A trail for an avatar out in the world.
  pub fn new() -> Self {
    Self::default()
  }

  /// Remembers the way back as the avatar goes into a place. `from` is the place it is
  /// leaving for the deeper one, or `None` out in the world, which needs no remembering;
  /// `x` and `z` are where it stood there, in meters.
  pub fn enter(&mut self, from: Option<P>, x: f64, z: f64) {
    if let Some(place) = from {
      self.steps.push((place, x, z));
    }
  }

  /// Takes the last step back: the place the avatar goes back out to and where it is put
  /// there, or `None` when the way back leads out into the world.
  pub fn leave(&mut self) -> Option<WayBack<P>> {
    self.steps.pop().map(|(place, x, z)| WayBack {
      place,
      x,
      z: z + BACK_FROM_DOOR,
    })
  }

  /// The places passed through, outermost first.
  pub fn places(&self) -> impl Iterator<Item = &P> {
    self.steps.iter().map(|(place, _, _)| place)
  }
}
