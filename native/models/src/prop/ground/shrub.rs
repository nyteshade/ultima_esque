//! Shrubs: `shrub_a` and `shrub_b`.

use rules::color::srgb_to_linear;

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::{nearest, real};
use crate::prop::Prop;
use crate::shape::{Shape, lump};

use super::dice::Dice;
use super::leaves::{cluster, leaf};
use super::parts::Parts;
use super::shrub_look::ShrubLook;
use super::shrub_mass::Mass;
use super::shrub_wood::wood;

/// A clump's half-height as a share of its radius: a browsed shrub is a flattened ball.
/// Same value as the `flat` of 0.75 in `renderer/models/props/shrub.js`, a little lower
/// so three clumps read as one spreading shrub.
const FLAT: f64 = 0.7;

/// Colour of the shade inside a clump: leaf green in deep shade. Same value as
/// `CORE_COLOR` in `renderer/models/foliage.js`, darkened, since it stands for the
/// unlit twigs and leaves inside the head.
const CORE: [u8; 3] = [0x2c, 0x42, 0x28];

/// Size of the dark inside of a clump, as a share of the clump's: the leaves fill the
/// shell outside it, a third of the radius deep, as far as light gets into a dense
/// shrub.
const CORE_SHARE: f64 = 0.7;

/// Squares to a quarter of the way round a clump's skin up close.
const SKIN_CELLS: usize = 10;

/// The fewest leaves kept: one in eight, on the rung past the middle distance.
const MOST_EVERY: usize = 8;

/// How far a cluster's leaves spread from the twig's end, as a multiple of a leaf's
/// length.
const CLUSTER_SPREAD: f64 = 0.5;

/// The share of a leaf's length by which it reaches out of the head, on average: leaves
/// are splayed to every side but favour outward.
const LEAF_OUTWARD: f64 = 0.75;

/// How much one shrub's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// How much one cluster's brightness differs from another's, as a share either way.
const TONE_SPREAD: f64 = 0.14;

/// How many tones the leaves of a clump are painted in.
const TONES: usize = 4;

/// How much darker the underside of a clump's skin is than its top.
const UNDERSIDE: f64 = 0.4;

/// How far the colour of a clump's far-off skin wanders, as a share: the light and
/// shade of its leaves.
const SKIN_MOTTLE: f64 = 0.16;

/// How bright a clump's far-off skin is against its leaves: some of what shows between
/// the lit leaves is the shade inside, which a smooth skin has none of. Measured against
/// the leaves of the rung before it, which carry the same area of leaf as those up close,
/// seen from the south and the east.
const SKIN_TONE: f64 = 0.9;

/// How much darker the underside of a clump's far-off skin is than its top: little,
/// since leaves on a head's flank lean their faces to the sky and are nearly as bright
/// as those on top.
const SKIN_SHADE: f64 = 0.15;

/// Sets a shrub's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 1009;

/// A direction on the upper two thirds of a ball, one metre long, even over that part:
/// where a shrub carries leaves (its underside is bare).
fn leafy_direction(dice: &mut Dice) -> Vec3 {
  let height = dice.between(LOWEST_LEAF, 1.0);
  let turn = dice.angle();
  let ring = (1.0 - height * height).max(0.0).sqrt();

  Vec3::new(ring * turn.cos(), height, ring * turn.sin())
}

/// The lowest leaves on a clump, as the height of their direction from its middle: a
/// little below level.
const LOWEST_LEAF: f64 = -0.45;

/// A shrub: woody stems from the ground forking into branches and twigs that fill one or
/// more rounded heads, each closed over with clustered leaves.
pub(super) fn shrub(look: &ShrubLook, prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let reference = look.size.reference_height;
  let height = reference * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let bark = Paint::new(look.bark, Surface::Bark);
  let mut top: f64 = 0.0;

  for clump in look.clumps {
    let radius = clump.radius * reference;
    // Every clump stands as high as its width allows; the widest sets the height.
    let rise = radius * FLAT;
    let center = Vec3::new(
      clump.x * reference,
      look.leg * reference + rise,
      clump.z * reference,
    );
    // Each clump draws from its own run, so that how many leaves and flowers a finer
    // clump is given does not move the clumps after it.
    let mut dice = Dice::new(dice.seed(), SALT);
    let mass = Mass::new(center, radius, rise, &mut dice);
    let leafy = Paint::new(clump.color, Surface::Leaf);

    let crest = mass.top() + look.leaf.0 * LEAF_OUTWARD;

    top = top.max(crest);

    wood(&mut parts, &mut dice, look, &mass, bark, detail);

    if matches!(detail.lod, Lod::Far | Lod::Horizon) {
      // The skin takes the colour the leaves and the berries or flowers among them blur
      // to: the dots' share of the outside is their number to a square metre times the
      // area of each.
      let (dot, per_metre, size) = look.dots;
      let share = (per_metre * size * size).min(1.0);
      let (leaf, dot) = (srgb_to_linear(clump.color), srgb_to_linear(dot));
      let dotted = Paint::linear(
        [0, 1, 2].map(|channel| leaf[channel] + (dot[channel] - leaf[channel]) * share),
        Surface::Leaf,
      );
      // The skin is drawn in toward the head's crest, where the outermost leaves reach,
      // so the shrub is as tall from far off as it is up close.
      let (middle, top_tone) = (mass.center.y, look.far_top_tone);
      let anchor = Vec3::new(mass.center.x, crest, mass.center.z);
      let peak = Vec3::new(mass.center.x, mass.top(), mass.center.z);
      // Its underside is lifted toward the middle where the kind's leaves stop short of
      // the ground and the bare stems under them are seen through; not on the horizon,
      // where the stems are not drawn and the head would float.
      let horizon = detail.lod == Lod::Horizon;
      let drawn_in = |point: Vec3| {
        let lifted = if point.y < middle && !horizon {
          Vec3::new(
            point.x,
            middle + (point.y - middle) * look.far_underside,
            point.z,
          )
        } else {
          point
        };

        anchor + (lifted - peak) * look.far_share
      };
      let skin = if detail.lod == Lod::Horizon {
        // Twenty faces, turned so that one corner is the top.
        lump(1.0, 0, 0.0, prop.seed())
          .placed(&Frame::IDENTITY.turned_about(Vec3::Z, -CORNER_UP))
          .bent(|point| drawn_in(mass.point(point, 1.0)))
      } else {
        mass
          .skin(1.0, detail.sides(SKIN_CELLS * 2).max(2))
          .bent(drawn_in)
      };

      parts.leafy_solid(
        skin,
        dotted
          .toned(SKIN_TONE)
          .shaded(SKIN_SHADE)
          .mottled(SKIN_MOTTLE),
        Shading::Round,
        // Looking down on a head one sees between the leaves into its dark inside,
        // more so the narrower the leaves: the skin darkens toward its top by as much.
        move |point| {
          let up = ((point.y - middle) / rise).clamp(0.0, 1.0);

          1.0 - (1.0 - top_tone) * up * up
        },
      );

      continue;
    }

    parts.solid(
      mass.skin(CORE_SHARE, detail.sides(SKIN_CELLS)),
      Paint::new(CORE, Surface::Leaf).shaded(UNDERSIDE),
      Shading::Round,
      true,
    );
    foliage(&mut parts, &mut dice, look, &mass, leafy, detail);
  }

  // Scaled by the heads' own height, not by whatever reaches highest at this level (a
  // leaf up close, the skin from far off), so every level is the same size.
  parts.grown_by(height / top.max(f64::MIN_POSITIVE), height)
}

/// Adds the leaves of one clump, in clusters over its outside, and the berries or
/// flowers among them.
fn foliage(
  parts: &mut Parts,
  dice: &mut Dice,
  look: &ShrubLook,
  mass: &Mass,
  leafy: Paint,
  detail: Detail,
) {
  // One leaf in as many as the build is coarser than up close, the leaves kept made
  // larger so that the clump carries the same area of leaf at every rung: the eye sees
  // the share of the head the leaves cover, and the dark inside between them, by that
  // area alone. A cluster keeps the whole number of leaves nearest its share; past one
  // leaf to a cluster, clusters are left out instead.
  let every = nearest(detail.coarsening()).clamp(1, MOST_EVERY);
  let share = real(look.cluster) / real(every);
  let kept = share.min(1.0);
  let in_cluster = nearest(share).max(1);
  // Each kept leaf stands for this many leaves of the clump up close.
  let stands_for = real(look.cluster) / (kept * real(in_cluster));
  let larger = stands_for.sqrt();
  let clusters = nearest(mass.outside() * look.clusters_per_metre * detail.quality * kept);
  let size = (look.leaf.0 * larger, look.leaf.1 * larger);
  // Larger leaves are rooted deeper, so their tips reach where the small ones' did and
  // the head does not swell: by three quarters of their extra length, since leaves
  // lean outward more often than they lie along the surface.
  let outermost = 1.0 - (size.0 - look.leaf.0) * LEAF_OUTWARD / mass.radius;
  // How far out the leaves' tips reach, as a share of the way to the head's outside:
  // the leaves up close, rooted at its outside, reach out by their length as far as
  // they lean outward.
  let envelope = 1.0 + look.leaf.0 * LEAF_OUTWARD / mass.radius;
  let mut tones = vec![Shape::new(); TONES];
  // The flowers draw from their own run, so that how many clusters are kept does not
  // move them.
  let mut flowers = Dice::new(dice.seed(), SALT);

  for at in 0..clusters {
    let toward = leafy_direction(dice);
    let depth = dice.between(CORE_SHARE, outermost);
    let middle = mass.point(toward, depth);
    let Some(tone) = tones.get_mut(at % TONES) else {
      continue;
    };

    // Each cluster's leaves come from its own run of draws, so the clusters stand in the
    // same places at every level however many leaves each is given.
    let mut own = Dice::new(dice.seed(), SALT);

    cluster(
      &mut own,
      middle,
      mass.outward(toward),
      in_cluster,
      look.leaf.0 * CLUSTER_SPREAD,
      |root, along, aside| {
        // A leaf whose tip would stand out past the head's envelope is drawn back in
        // until it reaches it: the outermost leaves of every rung end on the same
        // rounded face, as on a head kept even by browsing or wind.
        let back = mass.overshoot(root + along * size.0, envelope);

        leaf(tone, root - back, along, aside, size.0, size.1);
      },
    );
  }

  for (at, tone) in tones.into_iter().enumerate() {
    let share = real(at) / real(TONES - 1);

    parts.sheet(
      tone,
      leafy.toned(1.0 - TONE_SPREAD + 2.0 * TONE_SPREAD * share),
      true,
    );
  }

  // The berries or flowers thin by the same one in `every`, each as many times the area.
  let (color, per_metre, size) = look.dots;
  let dots = nearest(mass.outside() * per_metre * detail.quality / real(every));
  let size = size * real(every).sqrt();
  let mut sheet = Shape::new();

  for _ in 0..dots {
    let toward = leafy_direction(&mut flowers);
    let out = mass.outward(toward);
    let aside = out.any_square().turned_about(out, flowers.angle());

    sheet.merge(&round_dot(
      mass.point(toward, DOT_DEPTH),
      aside,
      out.cross(aside),
      size,
    ));
  }

  parts.sheet(sheet, Paint::new(color, Surface::Leaf), true);
}

/// Corners round a berry or a flower: six, so it reads as round and not as a square.
const DOT_CORNERS: usize = 6;

/// A berry or a flower as a small flat round, a polygon of [`DOT_CORNERS`] corners about
/// `middle` in the plane of `aside` and `up` (each one metre long), covering as much as a
/// square `size` metres across: a square read as a flake of confetti, not a blossom.
fn round_dot(middle: Vec3, aside: Vec3, up: Vec3, size: f64) -> Shape {
  let corners = real(DOT_CORNERS);
  // A regular polygon of `n` corners at radius r covers n/2 r^2 sin(2 pi / n).
  let radius = size * (2.0 / (corners * (std::f64::consts::TAU / corners).sin())).sqrt();
  let mut shape = Shape::new();
  let centre = shape.point(middle);
  let rim: Vec<u32> = (0..DOT_CORNERS)
    .map(|corner| {
      let angle = std::f64::consts::TAU * real(corner) / corners;

      shape.point(middle + (aside * angle.cos() + up * angle.sin()) * radius)
    })
    .collect();

  for (at, &corner) in rim.iter().enumerate() {
    shape.triangle(centre, corner, rim[(at + 1) % DOT_CORNERS]);
  }

  shape
}

/// How far out the berries or flowers sit, as a share of the way from the clump's
/// middle to its outside: among the outermost leaves, where they show.
const DOT_DEPTH: f64 = 0.97;

/// How far an icosahedron built on three golden rectangles is turned to bring a corner
/// to the top, in radians: the angle whose tangent is one over the golden ratio, 31.7°.
const CORNER_UP: f64 = 0.553_574_358_897_045_3;
