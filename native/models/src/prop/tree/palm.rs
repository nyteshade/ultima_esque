//! The coconut palm.

use rules::color::srgb_to_linear;
use world::rng::Mulberry32;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;
use crate::shape::{ball, tube};

use super::broadleaf::{BARK_MOTTLE, BARK_SHADE};
use super::chance::{GOLDEN_ANGLE, any_bearing, between, spoke};
use super::fit::fit_height;
use super::leaf::Leaf;
use super::palette::{COCONUT, PALM_BARK, PALM_FROND, PALM_FROND_DARK};
use super::sizes::PALM_HEIGHT;
use super::wood::SUNK;

/// Height of the top of the trunk, as a share of the palm's height: the rest is the
/// upright young fronds.
const TRUNK_SHARE: f64 = 0.86;

/// Radius of a coconut palm's trunk, in metres: 30 to 35 cm through all the way up.
const TRUNK_RADIUS: f64 = 0.17;

/// How much thicker the trunk is at the ground, as a share: the swollen bole.
const BOLE: f64 = 0.8;

/// Height over which the bole dies away, in metres.
const BOLE_HEIGHT: f64 = 0.9;

/// How far the top of the trunk stands from over its foot, as a share of its length.
/// The browser version's palm leans by about a quarter; coconut palms on a shore lean
/// between a tenth and a third.
const LEAN: (f64, f64) = (0.1, 0.28);

/// Rings of leaf scar up the trunk up close: one every quarter metre.
const TRUNK_RINGS: usize = 64;

/// How much the trunk swells at each leaf scar, as a share of its radius.
const RING_SWELL: f64 = 0.06;

/// Sides of the trunk up close.
const TRUNK_SIDES: usize = 14;

/// Fronds in the crown. A coconut palm carries 25 to 35; twenty read as full without
/// hiding each other.
const FRONDS: usize = 20;

/// Length of a frond, in metres: coconut fronds are 4 to 6 m.
const FROND_LENGTH: f64 = 4.8;

/// How far above level the youngest fronds stand and how far below it the oldest hang
/// at their foot, in degrees.
const FROND_PITCH: (f64, f64) = (68.0, -18.0);

/// How far a frond's tip sags below the line of its foot, as a share of its length, for
/// the youngest fronds and for the oldest.
const FROND_SAG: (f64, f64) = (0.25, 0.75);

/// Spans a frond's midrib is drawn in.
const FROND_SPANS: usize = 8;

/// Radius of a frond's midrib at its foot, in metres.
const MIDRIB_RADIUS: f64 = 0.04;

/// Pairs of leaflets along a frond up close. A real frond has about a hundred pairs;
/// forty wide ones cover the same blade.
const LEAFLET_PAIRS: usize = 40;

/// The share of a frond, from its foot, that is bare stalk.
const STALK: f64 = 0.14;

/// Length of the longest leaflets, at the middle of the frond, in metres.
const LEAFLET_LENGTH: f64 = 0.95;

/// Length of the shortest leaflets, at the frond's ends, as a share of the longest.
const LEAFLET_END: f64 = 0.35;

/// Width of a frond's blade taken up by one pair of leaflets, as a share of the gap to
/// the next pair: under one, so slits of sky show between them.
const LEAFLET_COVER: f64 = 0.8;

/// How far a leaflet hangs, as metres of "down" per metre.
const LEAFLET_DROOP: f64 = 0.55;

/// How far forward along the frond a leaflet points, beside straight out.
const LEAFLET_SWEEP: f64 = 0.35;

/// Coconuts in the bunch under the crown.
const COCONUTS: usize = 6;

/// Radius of a coconut in its husk, in metres: 25 to 30 cm long.
const COCONUT_RADIUS: f64 = 0.14;

/// How finely a coconut is cut up close: 320 triangles.
const COCONUT_CUTS: u32 = 2;

/// Width of a frond's whole blade, in leaflet lengths: one to each side of the midrib.
const BLADE_SPAN: f64 = 2.0;

/// Fronds in the horizon's stand-in, each one sheet.
const HORIZON_FRONDS: usize = 7;

/// A palm, or `None` for a prop that is not one.
pub(super) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  if prop.species != PropSpecies::PalmA {
    return None;
  }

  let mut rng = Mulberry32::new(prop.seed());
  let mut model = Model::new();
  let height = PALM_HEIGHT;
  let trunk = height * TRUNK_SHARE;
  let wind = Wind::Rising {
    foot: 0.0,
    top: height,
  };
  let lean = any_bearing(&mut rng) * (trunk * between(&mut rng, LEAN.0, LEAN.1));
  // The trunk leaves the ground leaning and straightens toward the light.
  let trunk_at = |share: f64| lean * (share * (2.0 - share)) + Vec3::Y * (trunk * share);
  let rings = detail.bands(TRUNK_RINGS);
  let mut path = vec![(trunk_at(0.0) - Vec3::Y * SUNK, TRUNK_RADIUS * (1.0 + BOLE))];

  for ring in 0..=rings {
    let at = trunk_at(real(ring) / real(rings));
    let swell = if detail.is_near() && ring % 2 == 1 {
      RING_SWELL
    } else {
      0.0
    };

    path.push((
      at,
      TRUNK_RADIUS * (1.0 + BOLE * (-at.y / BOLE_HEIGHT).exp() + swell),
    ));
  }

  model.solid.add(
    &tube(&path, detail.sides(TRUNK_SIDES)),
    &Paint::new(PALM_BARK, Surface::Bark)
      .mottled(BARK_MOTTLE)
      .shaded(BARK_SHADE)
      .blown(wind),
    Shading::Soft,
  );

  let top = trunk_at(1.0);
  let turn = between(&mut rng, 0.0, std::f64::consts::TAU);
  let fronds = if detail.lod == Lod::Horizon {
    HORIZON_FRONDS
  } else {
    FRONDS
  };

  for frond in 0..fronds {
    let age = real(frond) / real(fronds - 1);
    let out = spoke(Vec3::Y, turn + GOLDEN_ANGLE * real(frond));
    let pitch = (FROND_PITCH.0 + (FROND_PITCH.1 - FROND_PITCH.0) * age).to_radians();
    let sag = FROND_SAG.0 + (FROND_SAG.1 - FROND_SAG.0) * age;
    let length = FROND_LENGTH * between(&mut rng, 1.0 - FROND_VARIETY, 1.0 + FROND_VARIETY);
    let midrib = |share: f64| {
      top
        + (out * (pitch.cos() * share) + Vec3::Y * (pitch.sin() * share - sag * share * share))
          * length
    };
    let color = srgb_to_linear(if frond % 2 == 0 {
      PALM_FROND
    } else {
      PALM_FROND_DARK
    });

    frond_of(&mut model, &midrib, length, color, wind, detail);
  }

  if detail.shows(COCONUT_RADIUS) {
    for nut in 0..COCONUTS {
      let out = spoke(
        Vec3::Y,
        turn + std::f64::consts::TAU * real(nut) / real(COCONUTS),
      );
      let at = top + out * (TRUNK_RADIUS + COCONUT_RADIUS * NUT_TUCK)
        - Vec3::Y * (COCONUT_RADIUS * (1.0 + real(nut % 2)));

      model.solid.add(
        &ball(COCONUT_RADIUS, detail.cuts(COCONUT_CUTS)).moved(at),
        &Paint::new(COCONUT, Surface::Bark)
          .shaded(BARK_SHADE)
          .blown(wind),
        Shading::Round,
      );
    }
  }

  model.colliders.push(Collider::round(
    0.0,
    0.0,
    TRUNK_RADIUS * (1.0 + BOLE),
    height,
  ));
  fit_height(&mut model, height);

  Some(model)
}

/// How much one frond's length differs from the next, either way.
const FROND_VARIETY: f64 = 0.12;

/// How far a coconut's middle sits from the trunk's bark, as a share of its radius: the
/// bunch is tucked in against the trunk.
const NUT_TUCK: f64 = 0.7;

/// Adds one frond: its midrib as a tube and its leaflets as pairs of narrow sheets. The
/// coarser levels have fewer, wider leaflets over the same blade; the horizon's is one
/// sheet.
fn frond_of(
  model: &mut Model,
  midrib: &impl Fn(f64) -> Vec3,
  length: f64,
  color: rules::color::Rgb,
  wind: Wind,
  detail: Detail,
) {
  let heading_at =
    |share: f64| (midrib(share + HEADING_STEP) - midrib(share - HEADING_STEP)).unit_or(Vec3::Y);

  if detail.lod == Lod::Horizon {
    let along = (midrib(1.0) - midrib(0.0)).unit_or(Vec3::Y);
    let aside = along.cross(Vec3::Y).unit_or(Vec3::X);

    Leaf {
      base: midrib(0.0),
      along,
      face: aside.cross(along),
      length: (midrib(1.0) - midrib(0.0)).length(),
      width: LEAFLET_LENGTH * BLADE_SPAN,
      fold: 0.0,
      normal: Vec3::Y,
      color,
      wind: 1.0,
    }
    .add_to(&mut model.sheets);

    return;
  }

  if detail.shows(MIDRIB_RADIUS) {
    let path: Vec<(Vec3, f64)> = (0..=FROND_SPANS)
      .map(|span| {
        let share = real(span) / real(FROND_SPANS);

        (midrib(share), MIDRIB_RADIUS * (1.0 - share))
      })
      .collect();

    model.solid.add(
      &tube(&path, detail.sides(MIDRIB_SIDES)),
      &Paint::linear(color, Surface::Bark).blown(wind),
      Shading::Soft,
    );
  }

  let pairs = detail.bands(LEAFLET_PAIRS);
  let gap = length * (1.0 - STALK) / real(pairs);

  for pair in 0..pairs {
    let along_blade = (real(pair) + 0.5) / real(pairs);
    let share = STALK + (1.0 - STALK) * along_blade;
    let (at, heading) = (midrib(share), heading_at(share));
    let aside = heading.cross(Vec3::Y).unit_or(Vec3::X);
    // Longest at the middle of the blade, shortest at its ends.
    let reach = LEAFLET_LENGTH
      * (LEAFLET_END + (1.0 - LEAFLET_END) * (std::f64::consts::PI * along_blade).sin());

    for side in [-1.0, 1.0] {
      let along =
        (aside * side + heading * LEAFLET_SWEEP - Vec3::Y * LEAFLET_DROOP).unit_or(heading);
      let face = (Vec3::Y - along * along.y).unit_or(heading);

      Leaf {
        base: at,
        along,
        face,
        length: reach,
        width: gap * LEAFLET_COVER,
        fold: 0.0,
        normal: (face + Vec3::Y).unit_or(Vec3::Y),
        color,
        wind: share,
      }
      .add_to(&mut model.sheets);
    }
  }
}

/// How far to either side of a point on a frond its direction is measured over, as a
/// share of its length.
const HEADING_STEP: f64 = 0.02;

/// Sides of a frond's midrib up close.
const MIDRIB_SIDES: usize = 5;
