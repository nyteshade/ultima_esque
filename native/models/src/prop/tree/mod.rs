//! Trees and deadwood: broadleaves grown as a skeleton of limbs in bark under leaves,
//! conifers, palms, a dead tree, a fallen log, a stump and toadstools.

mod before_horizon;
mod broadleaf;
mod chance;
mod conifer;
mod deadwood;
mod dispatch;
mod fit;
mod leaf;
mod leaf_tint;
mod limb;
pub(crate) mod palette;
mod palm;
mod sizes;
mod stance;
mod timber;
mod toadstool;

pub(super) use dispatch::build;
pub(super) use sizes::size;
