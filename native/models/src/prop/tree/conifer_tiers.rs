//! A conifer seen from far off: skirted cones stacked up its trunk.

use rules::color::{lerp, srgb_to_linear};

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::Model;
use crate::number::real;
use crate::shape::lathe;

use super::broadleaf::BARK_SHADE;
use super::conifer::Kind;
use super::palette::SNOW;

/// Sides of a tier of the far-off stand-in up close, so that eight are left at the far
/// level, where a cone of fewer reads as a pyramid.
const TIER_SIDES: usize = 32;

/// Tiers of the far-off stand-in: enough for the saw-toothed outline of a fir.
const FAR_TIERS: usize = 5;

/// How far each far-off tier's skirt hangs below its widest point, as a share of the
/// tier's height.
const SKIRT: f64 = 0.18;

/// How far toward snow the upper side of a snowy bough is coloured.
pub(super) const SNOW_COVER: f64 = 0.85;

/// The share of a conifer's height that is bare trunk below the lowest boughs. Same
/// value as `bare` in `renderer/models/props/conifer.js`.
pub(super) const BARE_SHARE: f64 = 0.16;

/// How much shorter the top boughs are than the lowest, as a share. Same value as the
/// `0.82` in conifer.js.
pub(super) const TOP_SHORTENING: f64 = 0.86;

/// Adds the far-off stand-in for a conifer's boughs: a few closed, skirted cones
/// stacked up the trunk.
pub(super) fn far_tiers(model: &mut Model, kind: &Kind, top: Vec3, detail: Detail) {
  let tiers = if detail.lod == Lod::Horizon {
    1
  } else {
    FAR_TIERS
  };
  let bare = kind.height * BARE_SHARE;
  let band = (kind.height - bare) / real(tiers);

  for tier in 0..tiers {
    let rise = real(tier) / real(tiers);
    let foot = bare + band * real(tier);
    let radius = kind.width * (1.0 - rise * TOP_SHORTENING);
    // Each tier reaches a little into the one above, so no trunk shows between them.
    let peak = (foot + band * (1.0 + TIER_OVERLAP)).min(kind.height);
    let center = top * (foot / kind.height);
    let green = srgb_to_linear(kind.needles[tier % kind.needles.len()]);
    let color = if kind.snowy && tier % 2 == 1 {
      lerp(green, srgb_to_linear(SNOW), SNOW_COVER)
    } else {
      green
    };
    let paint = Paint::linear(color, Surface::Leaf)
      .shaded(BARK_SHADE)
      .blown(Wind::Rising {
        foot: 0.0,
        top: kind.height,
      });
    let shape = lathe(
      &[
        (radius * SKIRT_INSET, band * SKIRT),
        (radius, 0.0),
        (0.0, peak - foot),
      ],
      detail.sides(TIER_SIDES),
    )
    .moved(Vec3::new(center.x, foot, center.z));

    model.solid.add(&shape, &paint, Shading::Soft);
  }
}

/// How far each far-off tier reaches into the one above, as a share of a tier's height.
const TIER_OVERLAP: f64 = 0.45;

/// Radius of the hollow under a far-off tier's skirt, as a share of the tier's.
const SKIRT_INSET: f64 = 0.55;
