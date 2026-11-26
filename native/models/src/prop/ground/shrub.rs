//! Shrubs: `shrub_a` and `shrub_b`.

use std::f64::consts::TAU;

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::prop::{Prop, PropSize};
use crate::shape::{Shape, lump, tube};

use super::dice::Dice;
use super::leaves::cluster;
use super::parts::Parts;

/// One rounded mass of a shrub: where it stands and how wide it is, as shares of the
/// shrub's height, and the colour of its leaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Clump {
  /// Its middle, east of the shrub's, as a share of the height.
  x: f64,
  /// Its middle, south of the shrub's, as a share of the height.
  z: f64,
  /// Its radius on the ground, as a share of the height.
  radius: f64,
  /// Leaf colour, as sRGB bytes.
  color: [u8; 3],
}

/// What sets one kind of shrub apart from another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ShrubLook {
  /// Its size.
  pub(super) size: PropSize,
  /// Its clumps.
  clumps: &'static [Clump],
  /// Stems rising from the ground under each clump.
  stems: usize,
  /// Twig tips spread over each clump, each with two clusters of leaves.
  tips: usize,
  /// Leaves in each cluster up close.
  leaves: usize,
}

/// A round shrub of one mass. Colour of `shrub_a` in `renderer/models/props/index.js`,
/// whose single crown was 1.6 m across and 1.1 m high. A hazel, hawthorn or dogwood
/// kept low by browsing stands 0.7–2 m; 1.3 m at the catalog's 0.6–1.5 gives
/// 0.78–1.95 m.
pub(super) const SHRUB_A: ShrubLook = ShrubLook {
  size: PropSize {
    reference_height: 1.3,
    real_range: (0.7, 2.0),
    catalog_scale: (0.6, 1.5),
  },
  clumps: &[Clump {
    x: 0.0,
    z: 0.0,
    radius: 0.62,
    color: [0x62, 0x90, 0x4a],
  }],
  stems: 6,
  tips: 36,
  leaves: 20,
};

/// A low spreading shrub of three masses. Colours and layout of `shrub_b` in index.js
/// (offsets of -0.35/0, 0.35/0.2 and 0.05/-0.4 m and radii of 0.6, 0.5 and 0.45 m for a
/// shrub about 0.85 m high, here as shares of the height and drawn in a little). Gorse,
/// broom and juniper scrub stand 0.5–2 m; 1.2 m at the catalog's 0.5–1.5 gives 0.6–1.8 m.
pub(super) const SHRUB_B: ShrubLook = ShrubLook {
  size: PropSize {
    reference_height: 1.2,
    real_range: (0.5, 2.0),
    catalog_scale: (0.5, 1.5),
  },
  clumps: &[
    Clump {
      x: -0.35,
      z: 0.0,
      radius: 0.55,
      color: [0x74, 0x94, 0x4a],
    },
    Clump {
      x: 0.35,
      z: 0.2,
      radius: 0.47,
      color: [0x62, 0x85, 0x43],
    },
    Clump {
      x: 0.05,
      z: -0.4,
      radius: 0.42,
      color: [0x80, 0x99, 0x4e],
    },
  ],
  stems: 4,
  tips: 22,
  leaves: 14,
};

/// Colour of the stems. Same value as in `renderer/models/props/shrub.js`.
const STEM: [u8; 3] = [0x4a, 0x3a, 0x28];

/// Colour of the shade inside a clump: leaf green in deep shade. Same value as
/// `CORE_COLOR` in `renderer/models/foliage.js`.
const CORE: [u8; 3] = [0x3c, 0x5c, 0x34];

/// A clump's height as a share of its width. Same value as the `flat` of 0.75 in
/// shrub.js, a little lower so three clumps read as a spreading shrub.
const CLUMP_FLAT: f64 = 0.7;

/// How high a clump's middle is, as a multiple of its half height: just over one, so
/// the stems show under it.
const CLUMP_LIFT: f64 = 1.08;

/// Radius of a stem at the ground, in metres: a two-finger stem, as a coppiced hazel's.
const STEM_RADIUS: f64 = 0.02;

/// How far out toward the clump's surface a stem reaches before it divides, as a share.
const FORK_AT: f64 = 0.5;

/// How far out the twigs' tips are, as a share of the way to the clump's surface: the
/// leaves beyond them make up the rest.
const TIP_AT: f64 = 0.9;

/// Sides of a stem up close.
const STEM_SIDES: usize = 5;

/// Length and width of a leaf, in metres: 9 cm by 5.5 cm, a hazel's.
const LEAF: (f64, f64) = (0.09, 0.055);

/// How far a cluster's leaves root from the twig, as a share of the clump's radius.
const CLUSTER_SPREAD: f64 = 0.22;

/// Radius of the shaded core, as a share of the clump's. The `0.55` of shrub.js, a
/// little less so the inner clusters of leaves stand clear of it.
const CORE_SHARE: f64 = 0.5;

/// How far out of round a clump's stand-in is pushed.
const CLUMP_LUMPINESS: f64 = 0.25;

/// How much darker a clump's underside is. Same value as the 0.38 spread of
/// `leafCrown`'s shading in foliage.js, rounded.
const UNDERSIDE: f64 = 0.4;

/// How much one shrub's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// Sets a shrub's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 401;

/// The middle of a clump and its radii (on the ground, and upward), in metres.
fn placed(clump: &Clump, height: f64) -> (Vec3, f64, f64) {
  let radius = clump.radius * height;
  let rise = radius * CLUMP_FLAT;

  (
    Vec3::new(clump.x * height, rise * CLUMP_LIFT, clump.z * height),
    radius,
    rise,
  )
}

/// A rounded stand-in for a clump: a lump of its size, cut `cuts` times.
fn mass(middle: Vec3, radius: f64, rise: f64, cuts: u32, seed: u32) -> Shape {
  lump(1.0, cuts, CLUMP_LUMPINESS, seed).placed(
    &Frame::IDENTITY
      .scaled(Vec3::new(radius, rise, radius))
      .moved(middle),
  )
}

/// The stems, twigs and leaves of one clump.
fn grow(
  parts: &mut Parts,
  look: &ShrubLook,
  clump: &Clump,
  height: f64,
  dice: &mut Dice,
  detail: Detail,
) {
  let (middle, radius, rise) = placed(clump, height);
  let foot = Vec3::new(middle.x, 0.0, middle.z);
  let on_clump =
    |toward: Vec3, share: f64| middle + toward.stretched(Vec3::new(radius, rise, radius)) * share;
  let bark = Paint::new(STEM, Surface::Bark);
  let sides = detail.sides(STEM_SIDES);
  let leaves = detail.count(look.leaves).max(1);
  let leaf = (LEAF.0 * detail.spread(), LEAF.1 * detail.spread());
  let (mut light, mut dark) = (Shape::new(), Shape::new());
  let start = dice.angle();
  // The stems rise from the ground and stop part way out, where they divide.
  let forks: Vec<Vec3> = (0..look.stems)
    .map(|stem| {
      let turn =
        start + TAU * (real(stem) + dice.between(-STEM_JITTER, STEM_JITTER)) / real(look.stems);
      let level = Vec3::new(turn.cos(), 0.0, turn.sin());
      let toward = (level + Vec3::Y * dice.between(LOWEST_STEM, HIGHEST_STEM)).unit_or(Vec3::Y);
      let fork = on_clump(toward, FORK_AT);
      let root = foot + level * (radius * dice.between(ROOT_NEAR, ROOT_FAR));
      let knee = root.lerp(fork, HALFWAY) + Vec3::Y * (rise * KNEE_RISE);

      parts.solid(
        tube(
          &[
            (root, STEM_RADIUS),
            (knee, STEM_RADIUS * KNEE_TAPER),
            (fork, STEM_RADIUS * FORK_TAPER),
          ],
          sides,
        ),
        bark,
        Shading::Soft,
        true,
      );
      fork
    })
    .collect();

  // The twig tips are spread evenly over the clump's upper surface, as leaves spread to
  // the light; each twig runs from the nearest fork.
  for tip in 0..look.tips {
    let drop = (real(tip) + HALFWAY) / real(look.tips) * (1.0 - LOWEST_TIP);
    let lift = 1.0 - drop;
    let ring = (1.0 - lift * lift).max(0.0).sqrt();
    let turn = start + GOLDEN_ANGLE * real(tip);
    let aim = Vec3::new(ring * turn.cos(), lift, ring * turn.sin());
    let end = on_clump(aim, TIP_AT * dice.between(SHORTEST_TWIG, 1.0));
    let nearest = forks
      .iter()
      .copied()
      .min_by(|a, b| (*a - end).length().total_cmp(&(*b - end).length()));

    if let (Some(fork), true) = (nearest, detail.is_near()) {
      parts.solid(
        tube(&[(fork, STEM_RADIUS * FORK_TAPER), (end, 0.0)], sides),
        bark,
        Shading::Soft,
        true,
      );
    }

    // One cluster at the tip and one further in, so the mass has depth.
    for at in [end, on_clump(aim, INNER_CLUSTER_AT)] {
      let into = if dice.unit() < HALFWAY {
        &mut light
      } else {
        &mut dark
      };

      cluster(into, dice, at, aim, leaves, radius * CLUSTER_SPREAD, leaf);
    }
  }

  let green = Paint::new(clump.color, Surface::Leaf);

  parts.sheet(light, green, true);
  parts.sheet(dark, green.toned(DARK_LEAF), true);
  parts.solid(
    mass(
      middle,
      radius * CORE_SHARE,
      rise * CORE_SHARE,
      MASS_CUTS,
      dice.seed(),
    ),
    Paint::new(CORE, Surface::Leaf),
    Shading::Round,
    true,
  );
}

/// The angle between one twig tip and the next round the clump, in radians: the golden
/// angle, which spreads points evenly over a dome however many there are.
const GOLDEN_ANGLE: f64 = 2.399_963_229_728_653;

/// How far below the clump's middle the lowest twig tips reach, as a share of its half
/// height (negative is below).
const LOWEST_TIP: f64 = -0.35;

/// The shortest twig, as a share of the longest, so the outline is not a smooth dome.
const SHORTEST_TWIG: f64 = 0.82;

/// How far a stem's bearing strays from an even spacing, as a share of the spacing.
const STEM_JITTER: f64 = 0.3;

/// The least a stem climbs for each metre it runs out.
const LOWEST_STEM: f64 = 0.3;

/// The most a stem climbs for each metre it runs out.
const HIGHEST_STEM: f64 = 1.6;

/// The nearest a stem roots to the middle of its clump, as a share of the clump's radius.
const ROOT_NEAR: f64 = 0.03;

/// The farthest a stem roots from the middle of its clump, as a share of the radius.
const ROOT_FAR: f64 = 0.12;

/// How far a stem's middle is lifted off the straight line, as a share of the clump's
/// half height: stems leave the ground steeply and lean out higher up.
const KNEE_RISE: f64 = 0.15;

/// A stem's radius at its middle, as a share of its radius at the ground.
const KNEE_TAPER: f64 = 0.75;

/// A stem's radius where it divides, as a share of its radius at the ground.
const FORK_TAPER: f64 = 0.5;

/// How far out the inner cluster of each twig is, as a share of the way to the clump's
/// surface: just outside the shaded core.
const INNER_CLUSTER_AT: f64 = 0.62;

/// Half: the middle of a line, and an even chance.
const HALFWAY: f64 = 0.5;

/// How much darker half of a shrub's leaves are than the other half, so the mass has
/// depth.
const DARK_LEAF: f64 = 0.82;

/// A shrub: woody stems dividing into twigs under one or more rounded masses of leaf.
pub(super) fn shrub(look: &ShrubLook, prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = look.size.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);

  match detail.lod {
    Lod::Near | Lod::Middle => {
      for clump in look.clumps {
        grow(&mut parts, look, clump, height, &mut dice, detail);
      }
    }
    Lod::Far => {
      for clump in look.clumps {
        let (middle, radius, rise) = placed(clump, height);
        let paint = Paint::new(clump.color, Surface::Leaf).shaded(UNDERSIDE);

        parts.solid(
          mass(middle, radius, rise, MASS_CUTS, prop.seed()),
          paint,
          Shading::Round,
          true,
        );
      }
    }
    Lod::Horizon => {
      // One lump round all the clumps, in the first clump's colour.
      let reach = look
        .clumps
        .iter()
        .map(|clump| (clump.x.abs().max(clump.z.abs()) + clump.radius) * height)
        .fold(0.0, f64::max);
      let rise = look
        .clumps
        .iter()
        .map(|clump| placed(clump, height).2)
        .fold(0.0, f64::max);
      let color = look.clumps.first().map_or(CORE, |clump| clump.color);
      let paint = Paint::new(color, Surface::Leaf).shaded(UNDERSIDE);

      parts.solid(
        mass(
          Vec3::new(0.0, rise * CLUMP_LIFT, 0.0),
          reach,
          rise,
          0,
          prop.seed(),
        ),
        paint,
        Shading::Round,
        true,
      );
    }
  }

  parts.grown_to(height)
}

/// How many times the ball of a clump's rounded mass is cut: once, for 80 triangles.
const MASS_CUTS: u32 = 1;
