//! A small trading ship under one square sail, for the ships at sea.

use crate::detail::{Detail, Modelled};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::shape::{Station, bevel_block, sweep};

use super::sculpt::{limb, outward, slab};

/// A cog: a round-built trading ship of eleven metres with a castle aft, one mast and a
/// square sail. It floats with its waterline at y = 0 and sails toward +z, as the
/// browser's ship does (`buildShip` in ships.js, a hull 8 m long with a sail of 3.9 m);
/// this one is built plank-true in its lines, its sail bellied by the wind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cog;

/// The hull's cross-section amidships, as (side, up) in metres from the waterline: a
/// round bilge and a flat-topped deck 3.2 m across.
const SECTION: [(f64, f64); 9] = [
  (-1.6, 1.0),
  (-1.56, 0.3),
  (-1.32, -0.32),
  (-0.82, -0.66),
  (0.0, -0.76),
  (0.82, -0.66),
  (1.32, -0.32),
  (1.56, 0.3),
  (1.6, 1.0),
];

/// Height of the deck amidships above the waterline, in metres: the top of [`SECTION`].
const DECK: f64 = 1.0;

/// The hull along its length: (place from stern to bow, in metres, and the section's
/// size there as a share of amidships). A broad transom aft, the bow drawn to a point.
const LINES: [(f64, f64); 9] = [
  (-5.0, 0.64),
  (-4.0, 0.86),
  (-2.0, 0.98),
  (0.0, 1.0),
  (2.0, 0.96),
  (3.5, 0.8),
  (4.6, 0.52),
  (5.3, 0.22),
  (5.6, 0.0),
];

/// How far the deck rises toward the ends, in metres at bow and stern: the sheer.
const SHEER: f64 = 0.45;

/// Half the hull's length, for the sheer's curve.
const HALF_LENGTH: f64 = 5.6;

/// The castle aft: width, height, length and where its middle is along the hull.
const CASTLE: [f64; 4] = [2.7, 1.25, 2.4, -3.7];

/// The mast's foot, its head and their radii; the yard across it, half its length and
/// its radius; the sail hung from it, its width, its depth and how far the wind bellies
/// it forward.
const MAST: (Vec3, Vec3, f64, f64) = (
  Vec3::new(0.0, 0.8, 0.6),
  Vec3::new(0.0, 9.0, 0.6),
  0.15,
  0.09,
);
/// See [`MAST`].
const YARD: (f64, f64, f64) = (7.5, 2.9, 0.075);
/// See [`MAST`].
const SAIL: (f64, f64, f64) = (5.4, 4.4, 0.55);

/// The shrouds and stays: from the masthead to points on the hull.
const RIGGING: [Vec3; 6] = [
  Vec3::new(1.5, 1.2, -0.6),
  Vec3::new(-1.5, 1.2, -0.6),
  Vec3::new(1.45, 1.2, 1.6),
  Vec3::new(-1.45, 1.2, 1.6),
  Vec3::new(0.0, 1.9, 7.3),
  Vec3::new(0.0, 2.5, -4.9),
];
/// The radius of a rope.
const ROPE: f64 = 0.022;

/// The bowsprit, from the bow out over the water.
const BOWSPRIT: [(Vec3, f64); 2] = [
  (Vec3::new(0.0, 1.3, 4.6), 0.11),
  (Vec3::new(0.0, 1.95, 7.4), 0.06),
];

/// The stern lantern: its middle and half-size, on its post at the stern rail.
const LANTERN: (Vec3, f64) = (Vec3::new(0.0, 3.25, -4.9), 0.16);

/// Timber of the hull and the darker wood of spars; sailcloth; rope.
const HULL: [u8; 3] = [0x6a, 0x4a, 0x2e];
/// See [`HULL`].
const SPAR: [u8; 3] = [0x4f, 0x3a, 0x26];
/// See [`HULL`].
const SAILCLOTH: [u8; 3] = [0xe9, 0xe2, 0xcf];
/// See [`HULL`].
const ROPE_COLOR: [u8; 3] = [0x3a, 0x30, 0x28];

/// Height of the deck at a place along the hull, in metres above the waterline.
fn deck_at(along: f64) -> f64 {
  let out = along / HALF_LENGTH;

  DECK + SHEER * out * out
}

impl Modelled for Cog {
  fn model(&self, detail: Detail) -> Model {
    let mut model = Model::new();
    let hull = Paint::new(HULL, Surface::Wood);
    let spar = Paint::new(SPAR, Surface::Wood);
    let stations: Vec<Station> = LINES
      .iter()
      .map(|&(along, scale)| Station {
        at: Vec3::new(0.0, deck_at(along) - DECK * scale, along),
        scale,
      })
      .collect();

    model.solid.add(
      &sweep(&SECTION, &stations, Vec3::Y, false),
      &hull,
      Shading::Soft,
    );

    let [width, height, length, along] = CASTLE;

    model.solid.add(
      &bevel_block(width, height, length, 0.05).moved(Vec3::new(0.0, deck_at(along) - 0.1, along)),
      &hull,
      Shading::Flat,
    );

    // A rail along each side of the deck, rising with the sheer.
    for side in [-1.0, 1.0] {
      let rail: Vec<(Vec3, f64)> = (0..=8)
        .map(|at| {
          let along = -4.8 + 9.6 * real(at) / 8.0;
          let scale = 1.0 - (along / HALF_LENGTH).powi(4);

          (
            Vec3::new(side * 1.58 * scale, deck_at(along) + 0.32, along),
            0.05,
          )
        })
        .collect();

      model
        .solid
        .add(&limb(&detail, &rail, 6), &hull, Shading::Round);
    }

    let (foot, head, foot_radius, head_radius) = MAST;

    model.solid.add(
      &limb(&detail, &[(foot, foot_radius), (head, head_radius)], 12),
      &spar,
      Shading::Round,
    );

    let (yard_height, half, yard_radius) = YARD;
    let yard_at = Vec3::new(0.0, yard_height, foot.z + foot_radius);

    model.solid.add(
      &limb(
        &detail,
        &[
          (yard_at - Vec3::new(half, 0.0, 0.0), yard_radius * 0.7),
          (yard_at, yard_radius),
          (yard_at + Vec3::new(half, 0.0, 0.0), yard_radius * 0.7),
        ],
        8,
      ),
      &spar,
      Shading::Round,
    );

    let (sail_width, sail_depth, belly) = SAIL;
    let sail = outward(
      slab(1.0, 1.0, 0.03, detail.bands(12), detail.bands(10)).bent(|at| {
        let (across, down) = (at.x * 2.0, 0.5 - at.y);
        let fill = (1.0 - across * across) * (std::f64::consts::PI * down).sin();

        Vec3::new(
          at.x * sail_width,
          yard_height - 0.1 - down * sail_depth,
          yard_at.z + 0.12 + at.z + belly * fill,
        )
      }),
    );

    model.solid.add(
      &sail,
      &Paint::new(SAILCLOTH, Surface::Cloth).shaded(0.2),
      Shading::Round,
    );

    let rope = Paint::new(ROPE_COLOR, Surface::Cloth);

    for to in RIGGING {
      model.solid.add(
        &limb(&detail, &[(head, ROPE), (to, ROPE)], 4),
        &rope,
        Shading::Round,
      );
    }

    model
      .solid
      .add(&limb(&detail, &BOWSPRIT, 8), &spar, Shading::Round);

    let (lantern_at, size) = LANTERN;

    model.solid.add(
      &bevel_block(size, size * 1.3, size, 0.02)
        .moved(lantern_at - Vec3::new(0.0, size * 0.65, 0.0)),
      &Paint::new([0xff, 0xe0, 0xa0], Surface::LitGlass),
      Shading::Flat,
    );
    model.solid.add(
      &limb(
        &detail,
        &[
          (lantern_at - Vec3::new(0.0, 1.2, 0.0), 0.04),
          (lantern_at - Vec3::new(0.0, size * 0.65, 0.0), 0.03),
        ],
        6,
      ),
      &spar,
      Shading::Round,
    );

    model
  }
}
