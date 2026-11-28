//! How tall each tree and piece of deadwood is.

use crate::prop::prop_size::PropSize;
use crate::prop::species::PropSpecies;

/// Height of the oak at scale 1, in metres. A mature pedunculate oak (*Quercus robur*)
/// stands 20 to 40 m; grown in the open, where its crown has room, 20 to 30 m is usual.
/// The terrain catalog's 0.45–1.5 puts this one at 10.8 to 36 m. (The browser version's
/// was 7 m, a sapling under its own crown.)
pub(super) const OAK_HEIGHT: f64 = 24.0;

/// Height of the ash at scale 1, in metres. A common ash (*Fraxinus excelsior*) stands
/// 20 to 35 m full grown; the catalog's 0.45–1.5 puts this one at 9.9 to 33 m.
pub(super) const ASH_HEIGHT: f64 = 22.0;

/// Height of the rainforest tree at scale 1, in metres. Canopy trees of a lowland
/// rainforest stand 18 to 45 m; the catalog's 0.45–1.4 puts this one at 10.8 to 34 m.
pub(super) const JUNGLE_HEIGHT: f64 = 24.0;

/// Height of the acacia at scale 1, in metres. An umbrella thorn stands 4 to 12 m; the
/// catalog's 0.45–1.3 puts this one at 3.3 to 9.75 m.
pub(super) const ACACIA_HEIGHT: f64 = 7.5;

/// Height of the fir at scale 1, in metres. Spruces of 30 m would bury a world of 10 m
/// tiles, so this is a balsam fir, which bears cones at 10 m and seldom passes 20; the
/// catalog's 0.45–1.5 puts it at 5.8 to 19.5 m.
pub(super) const FIR_HEIGHT: f64 = 13.0;

/// Height of the spruce at scale 1, in metres: a white spruce, 15 to 30 m, the tallest
/// tree in the world on purpose. The catalog's 0.45–1.5 puts it at 8.5 to 28.5 m.
pub(super) const SPRUCE_HEIGHT: f64 = 19.0;

/// Height of the snow-laden fir at scale 1, in metres: a subalpine fir, 6 to 20 m. The
/// catalog's 0.45–1.5 puts it at 5.4 to 18 m.
pub(super) const SNOW_FIR_HEIGHT: f64 = 12.0;

/// Height of the palm at scale 1, in metres. A coconut palm stands 15 to 30 m; the
/// catalog's 0.45–1.4 puts this one at 8.5 to 26.6 m.
pub(super) const PALM_HEIGHT: f64 = 19.0;

/// Height of the dead tree at scale 1, in metres. A snag is what is left of a tree
/// after its top has gone: 4 to 12 m. The catalog's 0.8–1.3 puts this one at 5.6 to 9.1.
pub(super) const DEAD_TREE_HEIGHT: f64 = 7.0;

/// Height of the fallen log's highest point at scale 1, in metres: a trunk half a metre
/// through with a branch stub standing from it. Real windfalls lie 0.25 to 1 m high;
/// the catalog's 0.5–1.3 puts this one at 0.35 to 0.91 m.
pub(super) const LOG_HEIGHT: f64 = 0.7;

/// Height of the stump at scale 1, in metres. A tree is felled at knee to thigh height,
/// 0.3 to 0.8 m; the catalog's 0.7–1.3 puts this one at 0.35 to 0.65 m. Same value as
/// the stump in `renderer/models/props/deadwood.js`.
pub(super) const STUMP_HEIGHT: f64 = 0.5;

/// Height of the tallest toadstool of a clump at scale 1, in metres. A fly agaric
/// stands 5 to 30 cm; the catalog's 0.7–1.6 puts this one at 11 to 26 cm.
pub(super) const TOADSTOOL_HEIGHT: f64 = 0.16;

/// The size of a tree or a piece of deadwood, or `None` for a prop that is neither.
pub(in crate::prop) fn size(species: PropSpecies) -> Option<PropSize> {
  let (reference_height, real_range, catalog_scale) = match species {
    // The low end of each tree's range is a young tree of the same kind: a wood runs
    // from saplings at about a third of its tallest up to the tallest, and the catalog
    // stands the smallest at 0.45 of the reference height.
    PropSpecies::BroadleafA => (OAK_HEIGHT, (10.8, 36.0), (0.45, 1.5)),
    PropSpecies::BroadleafB => (ASH_HEIGHT, (9.9, 33.0), (0.45, 1.5)),
    PropSpecies::JungleA => (JUNGLE_HEIGHT, (10.8, 45.0), (0.45, 1.4)),
    PropSpecies::AcaciaA => (ACACIA_HEIGHT, (3.3, 12.0), (0.45, 1.3)),
    PropSpecies::ConiferA => (FIR_HEIGHT, (5.8, 20.0), (0.45, 1.5)),
    PropSpecies::ConiferB => (SPRUCE_HEIGHT, (8.5, 30.0), (0.45, 1.5)),
    PropSpecies::ConiferSnowA => (SNOW_FIR_HEIGHT, (5.4, 20.0), (0.45, 1.5)),
    PropSpecies::PalmA => (PALM_HEIGHT, (8.5, 30.0), (0.45, 1.4)),
    PropSpecies::DeadTreeA => (DEAD_TREE_HEIGHT, (4.0, 12.0), (0.8, 1.3)),
    PropSpecies::LogA => (LOG_HEIGHT, (0.25, 1.0), (0.5, 1.3)),
    PropSpecies::StumpA => (STUMP_HEIGHT, (0.3, 0.8), (0.7, 1.3)),
    PropSpecies::ToadstoolA | PropSpecies::ToadstoolB => {
      (TOADSTOOL_HEIGHT, (0.05, 0.30), (0.7, 1.6))
    }
    _ => return None,
  };

  Some(PropSize {
    reference_height,
    real_range,
    catalog_scale,
  })
}
