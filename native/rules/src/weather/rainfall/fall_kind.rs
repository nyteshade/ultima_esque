//! The three things that fall from the sky or blow through the air.

/// How one kind of precipitation looks and moves. Sizes are in meters and speeds in
/// meters a second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FallLook {
  /// How wide one drop or flake is drawn, in meters.
  pub width: f64,
  /// How long it is drawn, in meters.
  pub length: f64,
  /// How fast it falls, in meters a second.
  pub speed: f64,
  /// How fast it wanders from side to side at most, in meters a second.
  pub drift: f64,
  /// How fast a full wind carries it sideways, in meters a second, beyond the slant every
  /// falling thing takes.
  pub gust: f64,
  /// Its colour, as sRGB bytes.
  pub color: [u8; 3],
  /// How much of what is behind it it hides, 0–1.
  pub opacity: f64,
}

/// What is falling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallKind {
  /// Thin fast streaks.
  Rain,
  /// Slow round flakes that wander.
  Snow,
  /// Low flat streaks of sand, carried by the wind more than they fall.
  Dust,
}

/// Same values as `FALL_KINDS.rain` in rainfall.js.
const RAIN: FallLook = FallLook {
  width: 0.012,
  length: 0.55,
  speed: 21.0,
  drift: 0.0,
  gust: 0.0,
  color: [0xc9, 0xd6, 0xe4],
  opacity: 0.45,
};

/// Same values as `FALL_KINDS.snow`.
const SNOW: FallLook = FallLook {
  width: 0.052,
  length: 0.052,
  speed: 1.5,
  drift: 0.9,
  gust: 0.0,
  color: [0xff, 0xff, 0xff],
  opacity: 0.95,
};

/// Same values as `FALL_KINDS.dust`.
const DUST: FallLook = FallLook {
  width: 0.5,
  length: 0.025,
  speed: 0.35,
  drift: 1.4,
  gust: 13.0,
  color: [0xf2, 0xe6, 0xc4],
  opacity: 0.32,
};

impl FallKind {
  /// Every kind, in the order of `FALL_KINDS` in rainfall.js.
  pub const ALL: [Self; 3] = [Self::Rain, Self::Snow, Self::Dust];

  /// How this kind looks and moves.
  #[must_use]
  pub const fn look(self) -> FallLook {
    match self {
      Self::Rain => RAIN,
      Self::Snow => SNOW,
      Self::Dust => DUST,
    }
  }

  /// The kind's name, as rainfall.js keys it.
  #[must_use]
  pub const fn name(self) -> &'static str {
    match self {
      Self::Rain => "rain",
      Self::Snow => "snow",
      Self::Dust => "dust",
    }
  }
}
