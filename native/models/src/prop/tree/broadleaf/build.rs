//! Building a broadleaf tree at one level of detail.

use world::rng::Mulberry32;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::{narrow, real};
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;
use crate::prop::tree::before_horizon::before_horizon;
use crate::prop::tree::fit::fit_height;
use crate::prop::tree::timber::{Skin, add_bole, add_skin, cover, mean_colour};

use super::chains::limbs;
use super::crown_hull::{CrownHull, EMPTY_CONE_WIDENING};
use super::dead::build_dead;
use super::foliage::{Crown, Layer, SHOOT_OUTWARD, add_leaves, crown_normal, sprays};
use super::grow::{Grown, grow};
use super::hollows::shade_hollows;
use super::lianas::add_lianas;
use super::variety::varied;
use super::{acacia, ash, jungle, oak};

/// How far bark wanders in colour from point to point, as a share: lichen, damp and the
/// grey of old ridges against the brown of young furrows.
pub(in crate::prop::tree) const BARK_MOTTLE: f64 = 0.12;

/// How much darker the underside of a limb is than its top.
pub(in crate::prop::tree) const BARK_SHADE: f64 = 0.25;

/// How many shade leaves a crown has beside its sun leaves: nearly as many. A real
/// crown has two to three times the leaves this one is given, and most of those it
/// lacks are shade leaves.
const SHADE_LEAVES: f64 = 0.9;

/// How long a shade leaf is beside a sun leaf of the same tree: twice, so four times
/// the area. An oak's or a beech's shade leaves are up to twice the area of its
/// sun leaves and thinner; these are drawn as large again as that, since each
/// also stands for the leaves behind it that no budget could draw.
const SHADE_LEAF_SIZE: f64 = 2.0;

/// How bright a shade leaf is beside a sun leaf: what one layer of leaves lets through
/// and scatters, about seven tenths.
const SHADED_LIGHT: f64 = 0.7;

/// How far out along its shoot a shade leaf stands, as a share of the shoot's length:
/// two fifths, well behind the sun leaves at the shoot's end.
const SHADE_OUTWARD: f64 = 0.4;

/// How much a leaf counts toward what shows of a crown from a side, whatever way it
/// faces: a tenth, so that leaves turned away still show between the others.
const SHOWS_FACING: f64 = 0.1;

/// How finely the one shell that stands for a crown on the horizon is cut: 80
/// triangles, under the 100 a horizon's stand-in may have, since thousands are drawn.
const STAND_IN_CUTS: u32 = 1;

/// How far round from each corner the shell keeps where it is (the farthest east, west,
/// north, south and up) the corners near it are drawn in less, in degrees: the shell
/// rounds over each.
const STAND_IN_EASED_DEGREES: f64 = 25.0;

/// Half the angle of the cone that shell is smoothed over, in degrees: twenty, a main
/// limb's whole head of leaves, the smallest lump of a crown still there on the horizon.
const STAND_IN_CONE_DEGREES: f64 = 20.0;

/// The least the horizon's shell is drawn in to between its farthest corners, as a
/// share of its reach: two fifths, a crown that is mostly sky.
const STAND_IN_LEAST: f64 = 0.4;

/// How many times the search for that share halves its range: seven, which finds it
/// to under a hundredth.
const STAND_IN_HALVINGS: usize = 7;

/// How many times the shell's width and depth are evened against each other: each
/// time halves what is left of the difference between its two side views.
const STAND_IN_SKEWS: usize = 3;

/// Mixed into a tree's seed for its leaves, so that they are drawn the same whatever
/// was drawn for its wood. Any fixed number serves.
const LEAF_SALT: u32 = 0x6c65_6166;

/// A twig is in leaf from this share of the depth at which the crown's shade begins
/// (the shade is not sharp-edged: leaves hang on a little way into it) out to this far
/// past the crown's outline, as a share of the way out (twigs sag and upturn past it).
const LEAFY_FROM: f64 = 0.7;

/// See [`LEAFY_FROM`].
const LEAFY_TO: f64 = 1.15;

/// The share of a crown's leaf clusters, in any direction, inside the one shell that
/// stands for the whole crown on the horizon.
const STAND_IN_HOLDS: f64 = 1.0;

/// A broadleaf tree, or `None` for a prop that is not one.
pub(in crate::prop::tree) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  let species = match prop.species {
    PropSpecies::BroadleafA => oak::HABIT,
    PropSpecies::BroadleafB => ash::HABIT,
    PropSpecies::JungleA => jungle::HABIT,
    PropSpecies::AcaciaA => acacia::HABIT,
    PropSpecies::DeadTreeA => return Some(build_dead(prop, detail)),
    _ => return None,
  };
  let tinted = varied(&species, prop.seed());
  let Grown {
    habit,
    envelope,
    nodes,
  } = grow(&tinted, &mut Mulberry32::new(prop.seed()));

  let wind = Wind::Rising {
    foot: 0.0,
    top: habit.height,
  };
  let bark = Paint::new(habit.bark_color, Surface::Bark)
    .mottled(BARK_MOTTLE)
    .shaded(BARK_SHADE)
    .blown(wind);
  let mut model = Model::new();
  // A twig bears leaves only within the crown's leafy shell: a limb that was shaded
  // out below the crown, or deep inside it, ends bare.
  let all: Vec<_> = sprays(&nodes)
    .into_iter()
    .filter(|spray| {
      let depth = envelope.depth(spray.at);

      depth >= habit.shade_depth * LEAFY_FROM && depth <= LEAFY_TO
    })
    .collect();
  let skin = Skin {
    bark: &habit.bark,
    foot: &habit.foot,
    root_run: habit.root_run,
    paint: &bark,
    broken: None,
  };
  let crown = Crown {
    sprays: &all,
    envelope: &envelope,
    shade_depth: habit.shade_depth,
    foot: habit.crown_foot,
    top: habit.height,
  };
  // The shade leaves' seed; the sun leaves' is the next.
  let leaf_seed = prop.seed() ^ LEAF_SALT;
  // A crown's leaves are of two kinds, as a real crown's are: sun leaves at the ends of
  // the shoots, and behind them, in their shade, more leaves that are larger, thinner
  // and darker.
  let kinds = [
    Layer {
      share: SHADE_LEAVES,
      size: SHADE_LEAF_SIZE,
      tone: SHADED_LIGHT,
      out: SHADE_OUTWARD,
    },
    Layer {
      share: 1.0,
      size: 1.0,
      tone: 1.0,
      out: SHOOT_OUTWARD,
    },
  ];

  if detail.lod == Lod::Horizon {
    // One shell stands for the whole crown. It reaches as far as the ragged crown of
    // the rung before it does, then is drawn in until it covers what that crown
    // covers: the stand-in is measured against what it stands in for.
    let far = before_horizon(detail.quality);
    let mut ragged = Mesh::new();

    for (layer, seed) in kinds.iter().zip(leaf_seed..) {
      add_leaves(&mut ragged, &crown, &habit.leaves, layer, far, seed);
    }

    let foliage = ragged.clone();

    // Its wood counts too: a thin crown's limbs are much of what it covers.
    add_skin(&mut ragged, &limbs(&nodes), &skin, far, |_| false);

    let covered: Vec<[Vec3; 3]> = ragged.triangles().collect();
    // The shell is fitted to the crown's own leaves, not to the wood: a trunk runs down
    // to the ground, and a shell stretched to its foot would be a cone, not a crown.
    let crown_corners: Vec<Vec3> = foliage.triangles().flatten().collect();
    let places: Vec<Vec3> = all.iter().map(|spray| spray.at).collect();
    let shell = CrownHull {
      leaves: &places,
      center: envelope.center,
      cuts: STAND_IN_CUTS,
      cone_degrees: STAND_IN_CONE_DEGREES,
    }
    .fitted_shell(STAND_IN_HOLDS, &crown_corners);

    // The shell keeps the corners that reach farthest each way, so the crown's
    // outline stays where it is, and every other corner is drawn in toward the
    // crown's middle until the shell covers, as the mean of the views from the south,
    // the east and above, what the leaves and limbs of the rung before it cover. The share is
    // found by halving: the cover falls steadily as the corners are drawn in.
    let cell = far.smallest_shown();
    let center = envelope.center;
    let views: [fn(Vec3) -> (f64, f64); 3] = [
      |point| (point.x, point.z),
      |point| (point.x, point.y),
      |point| (point.z, point.y),
    ];
    let wanted = views.map(|flat| cover(&covered, cell, flat));
    let farthest: Vec<usize> = [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z, Vec3::Y]
      .into_iter()
      .filter_map(|way| {
        (0..shell.points.len()).max_by(|&a, &b| {
          shell.points[a]
            .dot(way)
            .total_cmp(&shell.points[b].dot(way))
        })
      })
      .collect();
    // Sideways and upright are drawn in by their own shares: the view from above sets
    // the first, and with that the views from the side set the second.
    // A corner kept where it is among its drawn-in neighbours stood up as a spike, and the
    // corner kept at the top made a peak, so the crowns read as pointed eggs. The corners
    // round each kept corner are drawn in the less the nearer they are to it, so the
    // shell rounds over it as a crown does over its topmost clump.
    let kept_ways: Vec<Vec3> = farthest
      .iter()
      .map(|&at| (shell.points[at] - center).unit_or(Vec3::Y))
      .collect();
    let eased_from = STAND_IN_EASED_DEGREES.to_radians().cos();
    let drawn_in = |east_west: f64, upright: f64, north_south: f64| {
      let mut dented = shell.clone();

      for point in &mut dented.points {
        let from = *point - center;
        let way = from.unit_or(Vec3::Y);
        let kept = kept_ways
          .iter()
          .map(|kept_way| {
            let near = ((way.dot(*kept_way) - eased_from) / (1.0 - eased_from)).clamp(0.0, 1.0);

            near * near * (3.0 - 2.0 * near)
          })
          .fold(0.0, f64::max);
        let drawn = Vec3::new(from.x * east_west, from.y * upright, from.z * north_south);

        *point = center + drawn + (from - drawn) * kept;
      }

      dented
    };
    let halved = |over: &dyn Fn(f64) -> f64| {
      let (mut least, mut most) = (STAND_IN_LEAST, 1.0);

      for _ in 0..STAND_IN_HALVINGS {
        let share = (least + most) / 2.0;

        if over(share) > 1.0 {
          most = share;
        } else {
          least = share;
        }
      }

      (least + most) / 2.0
    };
    let covers = |shape: &crate::shape::Shape, view: usize| {
      let faces: Vec<[Vec3; 3]> = shape.corners().collect();

      cover(&faces, cell, views[view]) / wanted[view].max(f64::MIN_POSITIVE)
    };
    let sideways = halved(&|share| covers(&drawn_in(share, 1.0, share), 0));
    let upright = halved(&|share| {
      let dented = drawn_in(sideways, share, sideways);

      (covers(&dented, 1) + covers(&dented, 2)) / 2.0
    });
    // A crown is seldom as wide from the south as from the east: what the view from
    // the south has over the one from the east is taken from the shell's width east
    // to west and given to its depth north to south, which leaves the view from above
    // as it is.
    let (mut east_west, mut north_south) = (sideways, sideways);

    for _ in 0..STAND_IN_SKEWS {
      let tried = drawn_in(east_west, upright, north_south);
      let skew = (covers(&tried, 1) / covers(&tried, 2).max(f64::MIN_POSITIVE)).sqrt();

      (east_west, north_south) = ((east_west / skew).min(1.0), (north_south * skew).min(1.0));
    }

    let shell = drawn_in(east_west, upright, north_south);
    // And it is lit as the leaves are. (Its colour is set corner by corner below, from
    // the leaves each corner stands for.)
    let paint = Paint::linear([0.0; 3], Surface::Leaf).blown(wind);

    add_bole(&mut model.solid, &limbs(&nodes), center.y, &bark);
    // (A sheet, as the leaves it stands for are, so that the game lights it as it
    // lights them: by that normal from both sides.)
    model.sheets.add(&shell, &paint, Shading::Round);
    // Every corner of it is lit as the leaves of the rung before it that lie its way from the
    // crown's middle are, taken together: by the mean of their normals, and dimmed by
    // how far those normals disagree (leaves that face every way are, together, less
    // bright than one card facing the sun).
    let way = |position: [f32; 3]| {
      let [x, y, z] = position.map(f64::from);

      (Vec3::new(x, y, z) - center).unit_or(Vec3::Y)
    };
    for vertex in &mut model.sheets.vertices {
      let toward = way(vertex.position);
      let (mut sum, mut count) = (Vec3::ZERO, 0_usize);
      let (mut shown, mut weight) = ([0.0; 3], 0.0);

      // A corner of the shell that stands where no leaf of the rung before it lies its
      // way (the underside of a crown, which the shell now reaches down to) looks in a
      // cone opened wider once, as [`CrownHull::reach`] does, before it falls back on the
      // whole crown's mean.
      for widening in [1.0, EMPTY_CONE_WIDENING] {
        let within = (STAND_IN_CONE_DEGREES * widening).to_radians().cos();

        for leaf in &foliage.vertices {
          if way(leaf.position).dot(toward) < within {
            continue;
          }

          let [x, y, z] = leaf.normal.map(f64::from);
          let normal = Vec3::new(x, y, z);

          sum = sum + normal;
          count += 1;

          // What shows of a leaf from this side is its colour, weighed by how much of it
          // faces that way: a leaf turned edge-on shows little, one facing the eye shows
          // all of it.
          let faces = normal.dot(toward).max(0.0) + SHOWS_FACING;

          for (channel, total) in shown.iter_mut().enumerate() {
            *total += f64::from(leaf.color[channel]) * faces;
          }

          weight += faces;
        }

        if count > 0 {
          break;
        }
      }

      let (lit, agree) = if count > 0 {
        let mean = sum * (1.0 / real(count));

        (mean.unit_or(toward), mean.length())
      } else {
        (crown_normal(toward), 1.0)
      };

      // The shell is painted the colour the leaves of its own side show, not one colour
      // for the whole crown: a crown is brighter seen from above, where its sun leaves
      // face the eye, than from the side, where its lower and inner leaves show between
      // them. One colour for the whole shell cannot be both, and the level before the
      // horizon is right from every side.
      let shown = if weight > 0.0 {
        shown.map(|channel| channel / weight)
      } else {
        mean_colour(&foliage)
      };

      vertex.normal = [narrow(lit.x), narrow(lit.y), narrow(lit.z)];
      vertex.color = shown.map(|channel| narrow(channel * agree));
    }

    shade_hollows(&mut model.sheets, center);
  } else {
    add_skin(&mut model.solid, &limbs(&nodes), &skin, detail, |_| false);
  }

  add_lianas(
    &mut model.solid,
    &nodes,
    habit.lianas,
    &bark,
    detail,
    prop.seed(),
  );

  if detail.lod != Lod::Horizon {
    for (layer, seed) in kinds.iter().zip(leaf_seed..) {
      add_leaves(
        &mut model.sheets,
        &crown,
        &habit.leaves,
        layer,
        detail,
        seed,
      );
    }
  }

  model
    .colliders
    .push(Collider::round(0.0, 0.0, habit.trunk_radius, habit.height));
  fit_height(&mut model, habit.height);

  Some(model)
}
