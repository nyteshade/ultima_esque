//! The few rabbits kept near the avatar.

use super::rabbit::Rabbit;
use super::rabbit_land::RabbitLand;

/// How many rabbits are kept near the avatar. Same value as `WARREN` in rabbit-warren.js.
pub const WARREN: usize = 7;

/// Coat of a hare of the snows, as red, green and blue bytes. Same value as
/// `WINTER_COAT` (`#eceae4`).
pub const WINTER_COAT: [u8; 3] = [0xec, 0xea, 0xe4];

/// The coats of the other rabbits: each takes the next in turn. Same values as
/// `RABBIT_COATS` (`#8a7358`, `#6f6252`, `#a08a6a`, `#5c5248`).
pub const RABBIT_COATS: [[u8; 3]; 4] = [
  [0x8a, 0x73, 0x58],
  [0x6f, 0x62, 0x52],
  [0xa0, 0x8a, 0x6a],
  [0x5c, 0x52, 0x48],
];

/// The rabbits in the grass around the avatar: `createRabbitWarren` in rabbit-warren.js.
/// Rabbits are out by day and at dusk, in dry weather, and keep to open country. In the
/// far north and south they are white.
#[derive(Debug, Clone, PartialEq)]
pub struct RabbitWarren {
  /// Every rabbit, found ground or not.
  rabbits: [Rabbit; WARREN],
}

impl Default for RabbitWarren {
  fn default() -> Self {
    Self::new()
  }
}

impl RabbitWarren {
  /// The warren before any rabbit has been found ground.
  #[must_use]
  pub fn new() -> Self {
    let mut index = 0.0;

    Self {
      rabbits: std::array::from_fn(|_| {
        let rabbit = Rabbit::new(index);

        index += 1.0;

        rabbit
      }),
    }
  }

  /// Moves every rabbit on by a frame of `dt` seconds, each in turn, and gives every one
  /// of the [`WARREN`], in a fixed order, as it now is. `avatar` is the avatar's place,
  /// in meters east and south; `out` is how willing rabbits are to be out, 0–1; `random`
  /// is a source of numbers from 0 up to but not 1.
  pub fn step<Blocked: Fn(f64, f64) -> bool>(
    &mut self,
    dt: f64,
    avatar: [f64; 2],
    out: f64,
    land: &RabbitLand<'_, Blocked>,
    random: &mut impl FnMut() -> f64,
  ) -> &[Rabbit; WARREN] {
    for rabbit in &mut self.rabbits {
      rabbit.step(dt, avatar, out, land, random);
    }

    &self.rabbits
  }
}
