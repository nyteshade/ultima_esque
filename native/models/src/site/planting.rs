//! What grows in a settlement, by the country it stands in.

use rules::interiors::climate::Climate;

use crate::prop::PropSpecies;

/// The tree a climate plants where people want shade or fruit: in a garden, a
/// churchyard, on a green. Broadleaves in temperate country, firs in the north, and
/// palms in the jungle and by the wells of dry country.
pub(super) fn garden_tree(climate: Climate) -> PropSpecies {
  match climate {
    Climate::Temperate => PropSpecies::BroadleafB,
    Climate::Boreal => PropSpecies::ConiferA,
    Climate::Cold => PropSpecies::ConiferSnowA,
    Climate::Arid | Climate::Tropic => PropSpecies::PalmA,
  }
}

/// The big tree a climate grows where there is room for one: on a green, in a
/// churchyard.
pub(super) fn great_tree(climate: Climate) -> PropSpecies {
  match climate {
    Climate::Temperate => PropSpecies::BroadleafA,
    Climate::Boreal => PropSpecies::ConiferB,
    Climate::Cold => PropSpecies::ConiferSnowA,
    Climate::Arid => PropSpecies::AcaciaA,
    Climate::Tropic => PropSpecies::PalmA,
  }
}

/// How many of the gardens that could hold a tree do, as a share: most where rain
/// falls, few in dry country, where a tree is watered by hand.
pub(super) fn tree_share(climate: Climate) -> f64 {
  match climate {
    Climate::Arid => ARID_TREES,
    Climate::Cold => COLD_TREES,
    Climate::Temperate | Climate::Boreal | Climate::Tropic => WET_TREES,
  }
}

/// The share of gardens with a tree in dry country: one in ten.
const ARID_TREES: f64 = 0.1;

/// The share of gardens with a tree in the snow: one in five.
const COLD_TREES: f64 = 0.2;

/// The share of gardens with a tree where rain falls: one in three, as orchard trees
/// stand in the back plots of surviving town plans.
const WET_TREES: f64 = 0.33;
