//! The four distances a model is built for.

/// How far off a model is meant to be seen from. Each level is used from four times the
/// distance of the one before it, where the same thing is a quarter the size on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lod {
  /// Up close, from arm's length out to [`Lod::Middle`]'s start. Everything is built.
  Near,
  /// Across a street or a field.
  Middle,
  /// Across a valley: the silhouette and the colour.
  Far,
  /// On the horizon: a stand-in of a few dozen triangles at most.
  Horizon,
}

/// Where [`Lod::Middle`] takes over from [`Lod::Near`], in metres: three tiles. Inside
/// that the avatar can walk up to a thing within a few seconds and look at it closely.
const MIDDLE_FROM_METRES: f64 = 30.0;

/// How many times farther off each level starts than the one before. Four makes a thing
/// a quarter the height on screen at each change, which is where half the sides round a
/// column leave the same error in pixels (the gap between a chord and its arc goes as
/// one over the square of the number of sides).
const STEP: f64 = 4.0;

impl Lod {
  /// The four levels, nearest first.
  pub const ALL: [Self; 4] = [Self::Near, Self::Middle, Self::Far, Self::Horizon];

  /// The level's place in [`Lod::ALL`].
  #[must_use]
  pub fn rank(self) -> usize {
    match self {
      Self::Near => 0,
      Self::Middle => 1,
      Self::Far => 2,
      Self::Horizon => 3,
    }
  }

  /// How many times farther off this level starts than [`Lod::Middle`] does, with
  /// [`Lod::Near`] counted as a quarter of that: 1/4, 1, 4, 16.
  fn reach(self) -> f64 {
    match self {
      Self::Near => 1.0 / STEP,
      Self::Middle => 1.0,
      Self::Far => STEP,
      Self::Horizon => STEP * STEP,
    }
  }

  /// The nearest distance the level is drawn at, in metres: 0, 30, 120 and 480.
  #[must_use]
  pub fn from_metres(self) -> f64 {
    match self {
      Self::Near => 0.0,
      other => MIDDLE_FROM_METRES * other.reach(),
    }
  }

  /// How many times coarser than [`Lod::Near`] the level may be built: 1, 4, 16, 64.
  /// A thing can be this many times larger and cover the same share of the screen.
  #[must_use]
  pub fn coarsening(self) -> f64 {
    self.reach() * STEP
  }

  /// The level to draw a model with at `distance` metres from the eye.
  #[must_use]
  pub fn at_distance(distance: f64) -> Self {
    let mut chosen = Self::Near;

    for level in Self::ALL {
      if distance >= level.from_metres() {
        chosen = level;
      }
    }

    chosen
  }
}
