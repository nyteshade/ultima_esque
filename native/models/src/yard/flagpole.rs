//! A flagpole in a stone socket, flying a banner.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::shape::ball;

use crate::landmark::kit::{Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{GREY_STONE, IRON, ROPE, STONE_MOTTLE, TIMBER};

/// Height of the pole above the ground, in metres: a 24 ft spar, tall enough to carry
/// a banner clear of a two-storey roof.
const HEIGHT: f64 = 7.2;

/// Radius of the pole at its foot and at its truck, in metres.
const POLE: (f64, f64) = (0.075, 0.04);

/// The stone socket the pole is stepped in: side and height, in metres.
const SOCKET: (f64, f64) = (0.6, 0.45);

/// How the socket's stone is dressed: pick marks 6 cm apart and 6 mm deep.
const PICKED: (f64, f64) = (0.06, 0.006);

/// Radius of the ball on the truck, in metres.
const TRUCK: f64 = 0.07;

/// The banner: its fly (length out from the pole) and its hoist (height), in metres.
/// Six feet by four.
const BANNER: (f64, f64) = (1.8, 1.2);

/// How far below the truck the banner's head is, in metres.
const BANNER_DOWN: f64 = 0.15;

/// How many waves run along the banner's fly, and how deep they are at its free end,
/// in metres.
const WAVES: (f64, f64) = (1.5, 0.16);

/// How far the banner's free end droops, in metres: a light air, not a gale.
const DROOP: f64 = 0.35;

/// Height of the middle stripe, as a share of the hoist.
const STRIPE: f64 = 1.0 / 3.0;

/// How much brighter the middle stripe is than the field.
const STRIPE_TONE: f64 = 1.9;

/// How the banner is cut up close: along its fly and up each stripe.
const BANNER_CUTS: (usize, usize) = (16, 3);

/// Radius of the halyard, in metres, and how far from the pole it hangs.
const HALYARD: (f64, f64) = (0.006, 0.09);

/// Height of the cleat the halyard is made fast to, in metres.
const CLEAT: f64 = 1.2;

/// How far the wind carries the banner, as a weight from 0 to 1.
const BANNER_WIND: f64 = 0.8;

/// Seed of the socket's pick marks. Any fixed number serves.
const SEED: u32 = 7_302;

/// Builds the flagpole, its banner `color` flying to the east.
pub(super) fn build(color: [u8; 3], detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(GREY_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let cloth = Paint::new(color, Surface::Cloth).blown(Wind::Even(BANNER_WIND));

  kit.collide(Collider::rect(
    0.0,
    0.0,
    SOCKET.0 / 2.0,
    SOCKET.0 / 2.0,
    SOCKET.1,
  ));
  kit.hewn_at(
    [SOCKET.0, SOCKET.1, SOCKET.0],
    Vec3::ZERO,
    PICKED,
    &stone,
    SEED,
  );
  kit.rod(
    (Vec3::ZERO, POLE.0),
    (Vec3::Y * HEIGHT, POLE.1),
    ROUND_SIDES,
    &Paint::new(TIMBER, Surface::Wood),
  );

  let head = HEIGHT - BANNER_DOWN;
  let (fly, hoist) = BANNER;
  let stripes = if kit.is_close() { 3 } else { 1 };

  for stripe in 0..stripes {
    let share = |up: f64| {
      if stripes == 1 {
        up
      } else {
        match stripe {
          0 => up * (1.0 - STRIPE) / 2.0,
          1 => (1.0 - STRIPE) / 2.0 + up * STRIPE,
          _ => (1.0 + STRIPE) / 2.0 + up * (1.0 - STRIPE) / 2.0,
        }
      }
    };
    let paint = if stripe == 1 {
      cloth.toned(STRIPE_TONE)
    } else {
      cloth
    };

    kit.cloth(
      BANNER_CUTS,
      |out, up| {
        Vec3::new(
          POLE.1 + fly * out,
          head - hoist * share(up) - DROOP * out * out,
          WAVES.1 * out * (TAU * WAVES.0 * out).sin(),
        )
      },
      &paint,
    );
  }

  if kit.is_near() {
    kit.add(
      &ball(TRUCK, kit.detail().cuts(2)).moved(Vec3::Y * (HEIGHT + TRUCK / 2.0)),
      &Paint::new(IRON, Surface::Metal),
      Shading::Round,
    );
    kit.rod(
      (Vec3::new(-HALYARD.1, CLEAT, 0.0), HALYARD.0),
      (Vec3::new(-POLE.1, HEIGHT, 0.0), HALYARD.0),
      THIN_SIDES,
      &Paint::new(ROPE, Surface::Cloth),
    );
    kit.rod(
      (Vec3::new(-HALYARD.1 - 0.05, CLEAT, 0.0), HALYARD.0 * 2.0),
      (Vec3::new(0.0, CLEAT, 0.0), HALYARD.0 * 2.0),
      THIN_SIDES,
      &Paint::new(IRON, Surface::Metal),
    );
  }

  kit.finish()
}
