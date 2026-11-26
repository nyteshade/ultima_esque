//! The broadleaf trees: oak, ash, rainforest tree and acacia.

use rules::color::{lerp, srgb_to_linear};
use world::rng::Mulberry32;

use crate::detail::{Detail, Lod};
use crate::mesh::{Paint, Surface, Wind};
use crate::model::{Collider, Model};
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;

use super::chance::between;
use super::crown_mass::{Mass, add_masses};
use super::fit::fit_height;
use super::foliage::{Crown, LeafLook, add_leaves};
use super::habit::Habit;
use super::limb::Limb;
use super::palette::{
  ACACIA_BARK, ACACIA_LEAF, ASH_LEAF, BROADLEAF_BARK, DEEP_SHADE, JUNGLE_BARK, JUNGLE_LEAF,
  OAK_LEAF,
};
use super::sizes::{ACACIA_HEIGHT, ASH_HEIGHT, JUNGLE_HEIGHT, OAK_HEIGHT};
use super::skeleton::grow;
use super::wood::{Roots, add_wood};

/// Radius of a tree's trunk at breast height at scale 1, in metres. Same value as the
/// girth the game's collision gives a tree (`GIRTH` in
/// `native/rules/src/collision/prop_colliders.rs`), and a fair trunk for a 13 m oak.
pub(super) const TRUNK_RADIUS: f64 = 0.32;

/// How far bark wanders in colour from point to point, as a share.
pub(super) const BARK_MOTTLE: f64 = 0.1;

/// How much darker the underside of a limb is than its top.
pub(super) const BARK_SHADE: f64 = 0.25;

/// How finely a mass of leaves is cut where there are many small ones (the middle
/// level): one cut below the far level's few large ones.
const SMALL_MASS_CUTS: u32 = 2;

/// How finely a mass of leaves is cut at the far level and for the horizon's stand-in.
const LARGE_MASS_CUTS: u32 = 3;

/// Where along a limb the leaves it carries are centred, as a share of its length.
const MASS_ALONG: f64 = 0.75;

/// Radius of the mass of leaves a limb carries, as a share of the limb's length.
const MASS_REACH: f64 = 0.55;

/// Radius of the dim mass inside the leaves a branch carries, as a share of the
/// branch's length: small enough to stay inside its leaves. Same proportion as the
/// `0.55` of the crown's radius in `crownCore`'s callers in
/// `renderer/models/props/broadleaf.js`.
const INSIDE_REACH: f64 = 0.3;

/// How far toward deep shade the masses inside a crown are coloured, 0–1: they are what
/// shows between the lit leaves.
const INSIDE_SHADE: f64 = 0.45;

/// One kind of broadleaf tree.
struct Kind {
  /// How it grows.
  habit: Habit,
  /// Its bark, as sRGB bytes.
  bark: [u8; 3],
  /// Its leaves.
  leaves: LeafLook,
  /// Height of its crown's masses as a share of their width. Same values as `flat` of
  /// the crowns in `renderer/models/props/index.js`.
  flat: f64,
}

/// The oak: a short trunk under a broad dome. An open-grown oak forks at about a
/// quarter of its height into five or six boughs that leave at 50 to 60 degrees and
/// carry a crown nearly as wide as the tree is tall; its leaves hang in sprays about
/// 0.4 m long. Each figure is described where [`Habit`] and [`LeafLook`] declare it.
fn oak() -> Kind {
  Kind {
    habit: Habit {
      height: OAK_HEIGHT,
      trunk_share: 0.26,
      trunk_radius: TRUNK_RADIUS,
      crown_radius: 5.6,
      boughs: 5,
      forks: 5,
      orders: 3,
      spread_degrees: 56.0,
      fork_degrees: 46.0,
      lift: 0.13,
      wander: 0.1,
      ceiling: 1.0,
      lean: 0.03,
      roots: 5,
      root_reach: 3.4,
      root_spring: 0.4,
      floor: 0.0,
    },
    bark: BROADLEAF_BARK,
    leaves: LeafLook {
      count: 12000,
      length: 0.42,
      slender: 0.6,
      droop: 0.25,
      color: srgb_to_linear(OAK_LEAF),
    },
    flat: 0.85,
  }
}

/// The ash: a taller trunk under a narrower, divided crown, as the browser version's
/// two-crowned `broadleaf_b` is. Its four boughs leave steeply (about 35 degrees) and
/// turn up, and its long compound leaves hang.
fn ash() -> Kind {
  Kind {
    habit: Habit {
      height: ASH_HEIGHT,
      trunk_share: 0.34,
      crown_radius: 3.9,
      boughs: 4,
      spread_degrees: 36.0,
      fork_degrees: 40.0,
      lift: 0.14,
      ..oak().habit
    },
    bark: BROADLEAF_BARK,
    leaves: LeafLook {
      count: 7000,
      length: 0.34,
      slender: 0.4,
      droop: 0.4,
      color: srgb_to_linear(ASH_LEAF),
    },
    flat: 0.85,
  }
}

/// The rainforest tree: a long bare trunk on buttress roots under a wide flat crown.
/// A canopy tree is bare for over half its height (0.7 in the browser version's
/// `jungle_a`), its buttresses leave the trunk above head height, and its leaves are
/// large.
fn jungle() -> Kind {
  Kind {
    habit: Habit {
      height: JUNGLE_HEIGHT,
      trunk_share: 0.58,
      trunk_radius: 0.42,
      crown_radius: 8.5,
      boughs: 7,
      spread_degrees: 62.0,
      fork_degrees: 50.0,
      lift: 0.06,
      roots: 5,
      root_reach: 4.5,
      root_spring: 1.6,
      ..oak().habit
    },
    bark: JUNGLE_BARK,
    leaves: LeafLook {
      count: 11000,
      length: 0.6,
      slender: 0.5,
      droop: 0.3,
      color: srgb_to_linear(JUNGLE_LEAF),
    },
    flat: 0.6,
  }
}

/// The acacia: a leaning trunk under a flat parasol. An umbrella thorn's boughs leave
/// at over 60 degrees and all its growth lies between about three quarters of its
/// height and its flat top (the browser version's `acacia_a` crowns are 0.3 as tall
/// as wide); its leaflets are small and held level.
fn acacia() -> Kind {
  Kind {
    habit: Habit {
      height: ACACIA_HEIGHT,
      trunk_share: 0.55,
      trunk_radius: 0.26,
      crown_radius: 5.0,
      boughs: 5,
      spread_degrees: 66.0,
      fork_degrees: 50.0,
      lift: 0.1,
      wander: 0.16,
      ceiling: 0.97,
      floor: 0.74,
      lean: 0.08,
      roots: 4,
      ..oak().habit
    },
    bark: ACACIA_BARK,
    leaves: LeafLook {
      count: 7000,
      length: 0.26,
      slender: 0.4,
      droop: 0.05,
      color: srgb_to_linear(ACACIA_LEAF),
    },
    flat: 0.3,
  }
}

/// The masses of leaves carried by the limbs of one order, each `reach` of its limb's
/// length in radius.
fn masses_of(limbs: &[Limb], order: u32, flat: f64, reach: f64) -> Vec<Mass> {
  limbs
    .iter()
    .filter(|limb| limb.order == order)
    .map(|limb| Mass {
      center: limb.at(MASS_ALONG).0,
      radius: limb.length() * reach,
      flat,
    })
    .collect()
}

/// A broadleaf tree, or `None` for a prop that is not one.
pub(super) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  let kind = match prop.species {
    PropSpecies::BroadleafA => oak(),
    PropSpecies::BroadleafB => ash(),
    PropSpecies::JungleA => jungle(),
    PropSpecies::AcaciaA => acacia(),
    _ => return None,
  };
  let habit = kind.habit;
  let mut rng = Mulberry32::new(prop.seed());
  let skeleton = grow(&habit, &mut rng);
  let turn = between(&mut rng, 0.0, std::f64::consts::TAU);
  let bark = Paint::new(kind.bark, Surface::Bark)
    .mottled(BARK_MOTTLE)
    .shaded(BARK_SHADE)
    .blown(Wind::Rising {
      foot: 0.0,
      top: habit.height,
    });
  // Each order of limb is a fraction the thickness of the one before, so one order
  // drops out at each level, as each level is seen from four times as far.
  let deepest = match detail.lod {
    Lod::Near => habit.orders,
    Lod::Middle => habit.orders.saturating_sub(1),
    Lod::Far => 1,
    Lod::Horizon => 0,
  };
  let mut model = Model::new();
  let inside = lerp(kind.leaves.color, srgb_to_linear(DEEP_SHADE), INSIDE_SHADE);
  let crown_height = habit.height * (1.0 - habit.trunk_share);

  add_wood(
    &mut model.solid,
    &skeleton.limbs,
    deepest,
    &Roots {
      count: habit.roots,
      reach: habit.root_reach,
      spring: habit.root_spring,
    },
    detail,
    &bark,
    turn,
  );

  match detail.lod {
    Lod::Near | Lod::Middle | Lod::Far => {
      // Leaves grow on the last two orders of limb; from far off, on the branches.
      let far = detail.lod == Lod::Far;
      let twigs: Vec<&Limb> = skeleton
        .limbs
        .iter()
        .filter(|limb| {
          if far {
            limb.order == 2
          } else {
            limb.order + 1 >= habit.orders
          }
        })
        .collect();
      let crown = Crown {
        twigs: &twigs,
        center: skeleton.crown_center,
        foot: habit.height * habit.trunk_share,
        top: habit.height,
        radius: habit.crown_radius,
      };
      add_leaves(&mut model.sheets, &crown, &kind.leaves, detail, &mut rng);

      // Under the leaves, from the middle distance on, masses of leaf colour: the dim
      // inside of each branch's leaves, and from far off the crown itself, bough by
      // bough. Up close the leaves alone make the crown, as on a real tree.
      match detail.lod {
        Lod::Middle => {
          let masses = masses_of(
            &skeleton.limbs,
            habit.orders.saturating_sub(1),
            kind.flat,
            INSIDE_REACH,
          );

          add_masses(
            &mut model.solid,
            &masses,
            inside,
            SMALL_MASS_CUTS,
            habit.height,
            detail,
            prop.seed(),
          );
        }
        Lod::Far => {
          let masses = masses_of(&skeleton.limbs, 1, kind.flat, MASS_REACH);

          add_masses(
            &mut model.solid,
            &masses,
            inside,
            LARGE_MASS_CUTS,
            habit.height,
            detail,
            prop.seed(),
          );
        }
        Lod::Near | Lod::Horizon => {}
      }
    }
    Lod::Horizon => {
      let whole = Mass {
        center: skeleton.crown_center,
        radius: habit.crown_radius,
        flat: crown_height / 2.0 / habit.crown_radius,
      };

      add_masses(
        &mut model.solid,
        &[whole],
        kind.leaves.color,
        LARGE_MASS_CUTS,
        habit.height,
        detail,
        prop.seed(),
      );
    }
  }

  model
    .colliders
    .push(Collider::round(0.0, 0.0, habit.trunk_radius, habit.height));
  fit_height(&mut model, habit.height);

  Some(model)
}
