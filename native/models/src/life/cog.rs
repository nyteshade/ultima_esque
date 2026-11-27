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

/// How far the castle's foot is sunk below the deck at its middle, in metres, so that no
/// gap shows where the deck rises under it.
const CASTLE_SINK: f64 = 0.1;

/// The round on the castle's edges, in metres.
const CASTLE_BEVEL: f64 = 0.05;

/// The rail along each side of the deck: how many lengths it is laid in, where it starts
/// along the hull and how long it runs, in metres.
const RAIL_SEGMENTS: usize = 8;
/// See [`RAIL_SEGMENTS`].
const RAIL_FROM: f64 = -4.8;
/// See [`RAIL_SEGMENTS`].
const RAIL_LENGTH: f64 = 9.6;

/// How sharply the rail draws in toward the ends, as the power of its place along the
/// hull: 4 keeps it full amidships and lets it fall away at bow and stern.
const RAIL_TAPER: i32 = 4;

/// How far out from the middle the rail stands amidships, in metres, and how far above
/// the deck.
const RAIL_OUT: f64 = 1.58;
/// See [`RAIL_OUT`].
const RAIL_HEIGHT: f64 = 0.32;

/// The rail's thickness, in metres, and how many sides it is round.
const RAIL_RADIUS: f64 = 0.05;
/// See [`RAIL_RADIUS`].
const RAIL_SIDES: usize = 6;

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

/// How many sides the mast is round.
const MAST_SIDES: usize = 12;

/// How many sides the yard is round, and how much thinner its ends are than its middle,
/// as a share of its radius.
const YARD_SIDES: usize = 8;
/// See [`YARD_SIDES`].
const YARD_END_SHARE: f64 = 0.7;

/// The sail's cloth: its thickness in metres, and how many bands it is cut into across
/// and down so that it can be bellied.
const SAIL_THICKNESS: f64 = 0.03;
/// See [`SAIL_THICKNESS`].
const SAIL_BANDS_ACROSS: usize = 12;
/// See [`SAIL_THICKNESS`].
const SAIL_BANDS_DOWN: usize = 10;

/// How far the sail hangs below the yard and stands before it, in metres.
const SAIL_DROP: f64 = 0.1;
/// See [`SAIL_DROP`].
const SAIL_FORWARD: f64 = 0.12;

/// How much darker the sailcloth is than its colour, 0–1.
const SAIL_SHADE: f64 = 0.2;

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

/// How many sides a rope is round.
const ROPE_SIDES: usize = 4;

/// The bowsprit, from the bow out over the water.
const BOWSPRIT: [(Vec3, f64); 2] = [
  (Vec3::new(0.0, 1.3, 4.6), 0.11),
  (Vec3::new(0.0, 1.95, 7.4), 0.06),
];

/// How many sides the bowsprit is round.
const BOWSPRIT_SIDES: usize = 8;

/// The stern lantern: its middle and half-size, on its post at the stern rail.
const LANTERN: (Vec3, f64) = (Vec3::new(0.0, 3.25, -4.9), 0.16);

/// How tall the lantern's glass is, as a share of its half-size, and how far its middle
/// stands above the point it is hung from.
const LANTERN_TALL: f64 = 1.3;
/// See [`LANTERN_TALL`].
const LANTERN_MIDDLE: f64 = 0.65;

/// The round on the lantern's edges, in metres.
const LANTERN_BEVEL: f64 = 0.02;

/// The lantern's glass, warm white.
const LANTERN_GLASS: [u8; 3] = [0xff, 0xe0, 0xa0];

/// The post the lantern hangs from: how far its foot is below the lantern's middle, in
/// metres, and the radius at its foot and at its head.
const LANTERN_POST_DROP: f64 = 1.2;
/// See [`LANTERN_POST_DROP`].
const LANTERN_POST_FOOT_RADIUS: f64 = 0.04;
/// See [`LANTERN_POST_DROP`].
const LANTERN_POST_HEAD_RADIUS: f64 = 0.03;

/// How many sides the lantern's post is round.
const LANTERN_POST_SIDES: usize = 6;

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
      &bevel_block(width, height, length, CASTLE_BEVEL).moved(Vec3::new(
        0.0,
        deck_at(along) - CASTLE_SINK,
        along,
      )),
      &hull,
      Shading::Flat,
    );

    // A rail along each side of the deck, rising with the sheer.
    for side in [-1.0, 1.0] {
      let rail: Vec<(Vec3, f64)> = (0..=RAIL_SEGMENTS)
        .map(|at| {
          let along = RAIL_FROM + RAIL_LENGTH * real(at) / real(RAIL_SEGMENTS);
          let scale = 1.0 - (along / HALF_LENGTH).powi(RAIL_TAPER);

          (
            Vec3::new(side * RAIL_OUT * scale, deck_at(along) + RAIL_HEIGHT, along),
            RAIL_RADIUS,
          )
        })
        .collect();

      model
        .solid
        .add(&limb(&detail, &rail, RAIL_SIDES), &hull, Shading::Round);
    }

    let (foot, head, foot_radius, head_radius) = MAST;

    model.solid.add(
      &limb(
        &detail,
        &[(foot, foot_radius), (head, head_radius)],
        MAST_SIDES,
      ),
      &spar,
      Shading::Round,
    );

    let (yard_height, half, yard_radius) = YARD;
    let yard_at = Vec3::new(0.0, yard_height, foot.z + foot_radius);

    model.solid.add(
      &limb(
        &detail,
        &[
          (
            yard_at - Vec3::new(half, 0.0, 0.0),
            yard_radius * YARD_END_SHARE,
          ),
          (yard_at, yard_radius),
          (
            yard_at + Vec3::new(half, 0.0, 0.0),
            yard_radius * YARD_END_SHARE,
          ),
        ],
        YARD_SIDES,
      ),
      &spar,
      Shading::Round,
    );

    let (sail_width, sail_depth, belly) = SAIL;
    let sail = outward(
      slab(
        1.0,
        1.0,
        SAIL_THICKNESS,
        detail.bands(SAIL_BANDS_ACROSS),
        detail.bands(SAIL_BANDS_DOWN),
      )
      .bent(|at| {
        let (across, down) = (at.x * 2.0, 0.5 - at.y);
        let fill = (1.0 - across * across) * (std::f64::consts::PI * down).sin();

        Vec3::new(
          at.x * sail_width,
          yard_height - SAIL_DROP - down * sail_depth,
          yard_at.z + SAIL_FORWARD + at.z + belly * fill,
        )
      }),
    );

    model.solid.add(
      &sail,
      &Paint::new(SAILCLOTH, Surface::Cloth).shaded(SAIL_SHADE),
      Shading::Round,
    );

    let rope = Paint::new(ROPE_COLOR, Surface::Cloth);

    for to in RIGGING {
      model.solid.add(
        &limb(&detail, &[(head, ROPE), (to, ROPE)], ROPE_SIDES),
        &rope,
        Shading::Round,
      );
    }

    model.solid.add(
      &limb(&detail, &BOWSPRIT, BOWSPRIT_SIDES),
      &spar,
      Shading::Round,
    );

    let (lantern_at, size) = LANTERN;

    model.solid.add(
      &bevel_block(size, size * LANTERN_TALL, size, LANTERN_BEVEL)
        .moved(lantern_at - Vec3::new(0.0, size * LANTERN_MIDDLE, 0.0)),
      &Paint::new(LANTERN_GLASS, Surface::LitGlass),
      Shading::Flat,
    );
    model.solid.add(
      &limb(
        &detail,
        &[
          (
            lantern_at - Vec3::new(0.0, LANTERN_POST_DROP, 0.0),
            LANTERN_POST_FOOT_RADIUS,
          ),
          (
            lantern_at - Vec3::new(0.0, size * LANTERN_MIDDLE, 0.0),
            LANTERN_POST_HEAD_RADIUS,
          ),
        ],
        LANTERN_POST_SIDES,
      ),
      &spar,
      Shading::Round,
    );

    model
  }
}
