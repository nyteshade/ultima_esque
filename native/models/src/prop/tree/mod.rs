//! Trees and deadwood: broadleaves grown as a skeleton of limbs in bark under leaves,
//! conifers, palms, a dead tree, a fallen log, a stump and toadstools.

mod broadleaf;
mod chance;
mod conifer;
mod conifer_tiers;
mod crown_mass;
mod cut_face;
mod dead_tree;
mod dispatch;
mod fit;
mod foliage;
mod habit;
mod leaf;
mod limb;
mod log;
mod needles;
mod palette;
mod palm;
mod sizes;
mod skeleton;
mod stump;
mod toadstools;
mod wood;

pub(super) use dispatch::build;
pub(super) use sizes::size;
