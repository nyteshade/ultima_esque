//! Building the dead tree at one level of detail.

use std::f64::consts::TAU;

use rules::color::{scale, srgb_to_linear};
use world::rng::Mulberry32;

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::real;
use crate::prop::prop::Prop;
use crate::prop::tree::before_horizon::before_horizon;
use crate::prop::tree::chance::between;
use crate::prop::tree::fit::fit_height;
use crate::prop::tree::limb::Limb;
use crate::prop::tree::palette::{DEAD_WOOD, LOG_BARK};
use crate::prop::tree::timber::{Skin, add_bole, add_skin, add_stem, full_width, mean_colour};
use crate::shape::{lump, ribbon};

use super::build::{BARK_MOTTLE, BARK_SHADE};
use super::chains::limbs;
use super::grow::{Grown, grow};
use super::snag;

/// Every limb of a dead tree has broken off where it was thinner than this, as a
/// radius in metres: wood under 7 cm through rots and falls within a few years.
const BROKEN_BELOW: f64 = 0.035;

/// How stiffly dead wood stands against the wind beside live: it has no leaves to catch
/// it, so it is given a tree twice as tall to bend over.
const STIFFNESS: f64 = 2.0;

/// Limbs drawn on the horizon beside the bole: the heaviest arms, each a straight
/// three-sided stick.
const HORIZON_LIMBS: usize = 14;

/// Plates of bark still hanging from the trunk up close.
const BARK_PLATES: usize = 7;

/// Height and width of a plate of loose bark, in metres, and how far its lower end has
/// curled away from the trunk.
const PLATE: (f64, f64, f64) = (0.55, 0.16, 0.07);

/// Radius of the rot hole in the trunk, as a share of the trunk's radius, and how far
/// up the bare trunk it is, as a share of the height to the first limb.
const HOLLOW: (f64, f64) = (0.42, 0.6);

/// How dark the inside of the hollow is beside the wood round it.
const HOLLOW_LIGHT: f64 = 0.12;

/// The dead tree.
pub(super) fn build_dead(prop: &Prop, detail: Detail) -> Model {
  let mut rng = Mulberry32::new(prop.seed());
  let Grown { habit, nodes, .. } = grow(&snag::HABIT, &mut rng);
  let wind = Wind::Rising {
    foot: 0.0,
    top: habit.height * STIFFNESS,
  };
  let wood = Paint::new(DEAD_WOOD, Surface::Bark)
    .mottled(BARK_MOTTLE)
    .shaded(BARK_SHADE)
    .blown(wind);
  let limbs = limbs(&nodes);
  let mut model = Model::new();

  if detail.lod == Lod::Horizon {
    // Painted the mean colour of the limbs of the rung before it, whose undersides are
    // in shade.
    let mut far = crate::mesh::Mesh::new();

    add_skin(
      &mut far,
      &limbs,
      &Skin {
        bark: &habit.bark,
        foot: &habit.foot,
        root_run: habit.root_run,
        paint: &wood,
        broken: Some(BROKEN_BELOW),
      },
      before_horizon(detail.quality),
      |_| false,
    );

    let wood = Paint::linear(mean_colour(&far), Surface::Bark)
      .shaded(BARK_SHADE)
      .blown(wind);

    add_bole(&mut model.solid, &limbs, habit.height, &wood);

    // The heaviest arms, each from where it leaves to where it broke.
    let mut arms: Vec<&Limb> = limbs.iter().filter(|limb| limb.order > 0).collect();

    arms.sort_by(|a, b| b.path[0].1.total_cmp(&a.path[0].1));

    // What a limb covers seen from the side, down to where it broke: its length
    // times its width, span by span.
    let covers = |limb: &Limb| -> f64 {
      limb
        .path
        .windows(2)
        .filter(|span| span[1].1 >= BROKEN_BELOW)
        .map(|span| (span[1].0 - span[0].0).length() * (span[0].1 + span[1].1))
        .sum()
    };
    let sticks: Vec<(Vec3, Vec3, f64)> = arms
      .iter()
      .take(HORIZON_LIMBS)
      .filter_map(|arm| {
        let (from, radius) = *arm.path.first()?;
        let (to, _) = *arm.path.iter().rfind(|station| station.1 >= BROKEN_BELOW)?;

        ((to - from).length() > radius).then_some((from, to, radius))
      })
      .collect();
    // The few arms drawn are thickened until together they cover what all the limbs
    // do. A stick that comes to a point covers its length times its foot's radius.
    let all: f64 = arms.iter().map(|arm| covers(arm)).sum();
    let drawn: f64 = sticks
      .iter()
      .map(|&(from, to, radius)| (to - from).length() * radius)
      .sum();
    let thicker = all / drawn.max(f64::MIN_POSITIVE);

    for (from, to, radius) in sticks {
      add_stem(
        &mut model.solid,
        &[(from, radius * thicker), (to, 0.0)],
        3,
        Vec3::Y,
        |_| full_width(3),
        &wood,
      );
    }
  } else {
    add_skin(
      &mut model.solid,
      &limbs,
      &Skin {
        bark: &habit.bark,
        foot: &habit.foot,
        root_run: habit.root_run,
        paint: &wood,
        broken: Some(BROKEN_BELOW),
      },
      detail,
      |_| false,
    );
  }

  let trunk = habit.trunk_radius;

  if detail.shows(trunk * HOLLOW.0) {
    // A rot hole where a limb was lost: a dark hollow set into the trunk's side.
    let bearing = between(&mut rng, 0.0, TAU);
    let out = Vec3::new(bearing.cos(), 0.0, bearing.sin());
    let at = Vec3::Y * (habit.fork_height * HOLLOW.1) + out * (trunk * HOLLOW_SET);
    let frame = Frame {
      x: Vec3::Y.cross(out) * (trunk * HOLLOW.0),
      y: Vec3::Y * (trunk * HOLLOW.0 * HOLLOW_TALL),
      z: out * (trunk * HOLLOW.0 * HOLLOW_PROUD),
      origin: at,
    };

    model.solid.add(
      &lump(1.0, detail.cuts(2), 0.15, prop.seed()).placed(&frame),
      // (Its rotten wood's grain runs up the trunk, as the trunk's does.)
      &Paint::linear(
        scale(srgb_to_linear(DEAD_WOOD), HOLLOW_LIGHT),
        Surface::Bark,
      )
      .along(Vec3::Y),
      Shading::Round,
    );
  }

  if detail.is_near() {
    // Plates of bark that have come loose at the bottom and hang by the top, their
    // grain up and down the trunk.
    let bark = Paint::new(LOG_BARK, Surface::Bark)
      .mottled(BARK_MOTTLE)
      .along(Vec3::Y);
    let (tall, wide, curl) = PLATE;

    for _ in 0..detail.count(BARK_PLATES) {
      let bearing = between(&mut rng, 0.0, TAU);
      let out = Vec3::new(bearing.cos(), 0.0, bearing.sin());
      let aside = Vec3::Y.cross(out) * (wide / 2.0);
      let top = Vec3::Y * between(&mut rng, 0.6, habit.fork_height) + out * (trunk * PLATE_STANDS);
      let strip: Vec<(Vec3, Vec3)> = (0..=PLATE_SPANS)
        .map(|span| {
          let down = real(span) / real(PLATE_SPANS);

          (
            top - Vec3::Y * (tall * down) + out * (curl * down * down),
            aside,
          )
        })
        .collect();

      model.sheets.add(&ribbon(&strip), &bark, Shading::Soft);
    }
  }

  model
    .colliders
    .push(Collider::round(0.0, 0.0, trunk, habit.height));
  fit_height(&mut model, habit.height);

  model
}

/// How far out from the trunk's middle the hollow's middle is set, as a share of the
/// trunk's radius: nearly at the surface, so that half of it is buried.
const HOLLOW_SET: f64 = 0.95;

/// How much taller than wide the hollow is: a rot hole runs along the grain.
const HOLLOW_TALL: f64 = 1.7;

/// How far the hollow's lump stands out of the trunk, as a share of its width: barely,
/// a rim of callus round a dark middle.
const HOLLOW_PROUD: f64 = 0.35;

/// How far from the trunk's middle a plate of bark hangs, as a share of the trunk's
/// radius: just clear of the ridges.
const PLATE_STANDS: f64 = 1.12;

/// Spans a plate of bark is drawn in, so that its curl is a curve.
const PLATE_SPANS: usize = 3;
