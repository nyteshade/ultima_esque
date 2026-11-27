//! Growth: leaves and blades scattered over a plant, each a small flat card.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::number::{index, nearest, real};
use crate::shape::{Shape, Station, prism, sweep};

use super::chance::Chance;
use super::kit::Kit;

/// How many brightnesses the leaves of one plant are painted in: sun leaves, shade
/// leaves and the ones between.
const TONES: usize = 3;

/// How far the brightest and the darkest leaves are from the middle, as a share.
const LEAF_TONE: f64 = 0.18;

/// How far a leaf is tipped out of the surface it grows from, at most, in radians:
/// leaves lie roughly along a clipped face but none lies flat in it.
const LEAF_TIP: f64 = 0.7;

/// How far a blade's tip is carried over, at most, as a share of its height: a strap
/// leaf or a reed bends flatwise, its upper face turning to the sky as it arches. A
/// third of this is the least any blade bends, and as much again is how far it may
/// lean edgewise.
const BLADE_LEAN: f64 = 0.3;

/// The share of [`BLADE_LEAN`] that is the least a blade bends, and the most it leans
/// edgewise.
const LEAST_LEAN: f64 = 1.0 / 3.0;

/// The shortest blade of a stand, as a share of the tallest.
const SHORTEST_BLADE: f64 = 0.7;

/// How wide a blade still is half way up, as a share of its foot.
const BLADE_WAIST: f64 = 0.6;

/// How much of its lean a blade has taken half way up: it bends more toward the tip.
const BLADE_BEND: f64 = 0.25;

/// How much wider the single triangle that stands for a blade on the horizon is than
/// the blade's foot, so that it covers what the waisted blade does (0.55 of width times
/// height against a triangle's half).
const WHOLE_BLADE: f64 = 1.1;

impl Kit {
  /// Adds leaves: `near` of them up close (fewer and larger farther off, covering the
  /// same area), each a pointed card `size.0` long and `size.1` wide. `at` draws where
  /// a leaf grows and which way the surface it grows from faces.
  pub(crate) fn leaves(
    &mut self,
    near: usize,
    size: (f64, f64),
    at: impl FnMut(&mut Chance) -> (Vec3, Vec3),
    paint: &Paint,
    seed: u32,
  ) {
    self.leaves_up_to(near, size, f64::INFINITY, at, paint, seed);
  }

  /// Adds leaves as [`Kit::leaves`] does, but never drawn longer than `largest`
  /// metres: for a plant that is itself small, whose leaves must not outgrow it.
  /// Where the leaves cannot grow, proportionally more of them are kept.
  pub(crate) fn leaves_up_to(
    &mut self,
    near: usize,
    size: (f64, f64),
    largest: f64,
    mut at: impl FnMut(&mut Chance) -> (Vec3, Vec3),
    paint: &Paint,
    seed: u32,
  ) {
    let mut chance = Chance::new(seed, 1);
    let grown = self.spread().min((largest / size.0).max(1.0));
    let (long, wide) = (size.0 * grown / 2.0, size.1 * grown / 2.0);
    let count = nearest(real(near) * self.detail().quality / (grown * grown));
    let mut cards = vec![Shape::new(); TONES];

    for leaf in 0..count {
      let (place, facing) = at(&mut chance);
      let facing = facing.unit_or(Vec3::Y);
      let stem = facing.any_square().turned_about(facing, chance.angle());
      let across = facing.cross(stem);
      let stem = stem.turned_about(across, chance.about(LEAF_TIP));
      let Some(card) = cards.get_mut(leaf % TONES) else {
        continue;
      };
      let first = index(card.points.len());

      card.point(place - stem * long);
      card.point(place + across * wide);
      card.point(place + stem * long);
      card.point(place - across * wide);
      // Wound so that the card's own normal is `facing`: up and out of the plant. A leaf
      // is lit by its own normal from both sides, so one wound the other way is dark
      // from every side.
      card.quad(first, first + 3, first + 2, first + 1);
    }

    for (tone, card) in cards.iter().enumerate() {
      let factor = 1.0 + LEAF_TONE * (real(tone) - 1.0);

      self.sheet_shaded(card, &paint.toned(factor), Shading::Flat);
    }
  }

  /// Adds a bank of growth drawn as one solid from far off (a hedge, a row of
  /// cabbages): a ridge `size` (length along x, height, width along z) with the middle
  /// of its foot at `base`, its two long top edges taken off `shoulder.0` metres in
  /// from each side and `shoulder.1` metres down. Where the leaves of a top and of a
  /// side meet they face both ways, up and out, and a box's sharp edge would light the
  /// whole top as if every leaf lay flat to the sky. Shoulders that meet make a ridge.
  /// Its two ends are drawn in to its foot over `hip` metres, as the round end of a
  /// row of plants is, or left square where `hip` is zero, as a clipped hedge's are.
  pub(crate) fn bank(
    &mut self,
    size: [f64; 3],
    base: Vec3,
    (shoulder, hip): ((f64, f64), f64),
    paint: &Paint,
  ) {
    let [long, high, wide] = size;
    let half = wide / 2.0;
    let (inward, down) = (shoulder.0.clamp(0.0, half), shoulder.1.clamp(0.0, high));
    // Shoulders that come down to the foot leave no upright side.
    let upright = down < high;
    let mut section = vec![(-half, 0.0)];

    if upright {
      section.push((-half, high - down));
    }

    if inward < half {
      section.push((-half + inward, high));
      section.push((half - inward, high));
    } else {
      section.push((0.0, high));
    }

    if upright {
      section.push((half, high - down));
    }

    section.push((half, 0.0));
    // Carried along +x the section's side axis is along -z; it is the same both ways.
    let hip = hip.clamp(0.0, long / 2.0);
    let ridge = if hip > 0.0 {
      let station = |along: f64, scale: f64| Station {
        at: base + Vec3::X * along,
        scale,
      };

      sweep(
        &section,
        &[
          station(-long / 2.0, 0.0),
          station(-long / 2.0 + hip, 1.0),
          station(long / 2.0 - hip, 1.0),
          station(long / 2.0, 0.0),
        ],
        Vec3::Y,
        false,
      )
    } else {
      prism(
        &section,
        base - Vec3::X * (long / 2.0),
        base + Vec3::X * (long / 2.0),
        Vec3::Y,
      )
    };

    self.add(&ridge, paint, Shading::Flat);
  }

  /// Adds blades: reeds, straws, stalks. `near` of them up close, each `size.0` tall and
  /// `size.1` wide at its foot, narrowing to a point and leaning its own way. `at`
  /// draws where each stands.
  pub(crate) fn blades(
    &mut self,
    near: usize,
    size: (f64, f64),
    mut at: impl FnMut(&mut Chance) -> Vec3,
    paint: &Paint,
    seed: u32,
  ) {
    let mut chance = Chance::new(seed, 2);
    // A blade keeps its height at every level, so fewer of them must each be wider by
    // as much as they are fewer: a quarter as many, four times as wide, at each level.
    let wider = self.spread();
    let stand = nearest(real(near) * self.detail().quality / wider);
    let mut shape = Shape::new();

    for _ in 0..stand {
      let foot = at(&mut chance);
      let turn = chance.angle();
      let half = Vec3::new(turn.cos(), 0.0, turn.sin()) * (size.1 * wider / 2.0);
      let height = size.0 * chance.between(SHORTEST_BLADE, 1.0);
      // Bent away from the face the card's own normal looks out of, so that the normal
      // of the arched part faces up and outward, and a little edgewise.
      let flatwise = Vec3::new(turn.sin(), 0.0, -turn.cos());
      let edgewise = Vec3::new(turn.cos(), 0.0, turn.sin());
      let lean = (flatwise * chance.between(BLADE_LEAN * LEAST_LEAN, BLADE_LEAN)
        + edgewise * chance.about(BLADE_LEAN * LEAST_LEAN))
        * height;
      let first = index(shape.points.len());

      if self.is_horizon() {
        shape.point(foot - half * WHOLE_BLADE);
        shape.point(foot + half * WHOLE_BLADE);
        shape.point(foot + Vec3::Y * height + lean);
        shape.triangle(first, first + 1, first + 2);

        continue;
      }

      shape.point(foot - half);
      shape.point(foot + half);
      shape.point(foot + Vec3::Y * (height / 2.0) + lean * BLADE_BEND + half * BLADE_WAIST);
      shape.point(foot + Vec3::Y * (height / 2.0) + lean * BLADE_BEND - half * BLADE_WAIST);
      shape.point(foot + Vec3::Y * height + lean);
      shape.quad(first, first + 1, first + 2, first + 3);
      shape.triangle(first + 3, first + 2, first + 4);
    }

    self.sheet_shaded(&shape, paint, Shading::Flat);
  }
}
