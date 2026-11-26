//! The dead tree: a snag with bare, broken limbs.

use world::rng::Mulberry32;

use crate::detail::{Detail, Lod};
use crate::mesh::{Paint, Surface, Wind};
use crate::model::{Collider, Model};
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;

use super::broadleaf::{BARK_MOTTLE, BARK_SHADE, TRUNK_RADIUS};
use super::chance::between;
use super::fit::fit_height;
use super::habit::Habit;
use super::palette::DEAD_WOOD;
use super::sizes::DEAD_TREE_HEIGHT;
use super::skeleton::grow;
use super::wood::{Roots, add_wood};

/// How a dead tree stands: what is left of a broadleaf once its twigs have gone. Few
/// boughs, three forks deep, crooked, a little drooped, leaning more than a live tree.
/// The trunk tapers as the browser version's does, from a 0.24 m foot.
const SNAG: Habit = Habit {
  height: DEAD_TREE_HEIGHT,
  trunk_share: 0.5,
  trunk_radius: TRUNK_RADIUS * BARKLESS,
  crown_radius: 2.6,
  boughs: 4,
  forks: 3,
  orders: 3,
  spread_degrees: 48.0,
  fork_degrees: 52.0,
  lift: -0.02,
  wander: 0.3,
  ceiling: 1.0,
  lean: 0.07,
  roots: 4,
  root_reach: 3.4,
  root_spring: 0.4,
  floor: 0.0,
};

/// A dead trunk's radius beside a live one's: its bark and sapwood have gone.
const BARKLESS: f64 = 0.85;

/// How stiffly dead wood stands against the wind beside live: it has no leaves to catch
/// it, so it is given a tree twice as tall to bend over.
const STIFFNESS: f64 = 2.0;

/// A dead tree, or `None` for a prop that is not one.
pub(super) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  if prop.species != PropSpecies::DeadTreeA {
    return None;
  }

  let mut rng = Mulberry32::new(prop.seed());
  let skeleton = grow(&SNAG, &mut rng);
  let turn = between(&mut rng, 0.0, std::f64::consts::TAU);
  let paint = Paint::new(DEAD_WOOD, Surface::Bark)
    .mottled(BARK_MOTTLE)
    .shaded(BARK_SHADE)
    .blown(Wind::Rising {
      foot: 0.0,
      top: SNAG.height * STIFFNESS,
    });
  let deepest = match detail.lod {
    Lod::Near => SNAG.orders,
    Lod::Middle => SNAG.orders - 1,
    Lod::Far | Lod::Horizon => 1,
  };
  let mut model = Model::new();

  add_wood(
    &mut model.solid,
    &skeleton.limbs,
    deepest,
    &Roots {
      count: SNAG.roots,
      reach: SNAG.root_reach,
      spring: SNAG.root_spring,
    },
    detail,
    &paint,
    turn,
  );
  model
    .colliders
    .push(Collider::round(0.0, 0.0, SNAG.trunk_radius, SNAG.height));
  fit_height(&mut model, SNAG.height);

  Some(model)
}
