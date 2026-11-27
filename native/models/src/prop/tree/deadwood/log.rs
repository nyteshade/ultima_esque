//! The fallen log.

use std::f64::consts::{PI, TAU};

use world::rng::Mulberry32;

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;
use crate::prop::tree::broadleaf::{BARK_MOTTLE, BARK_SHADE};
use crate::prop::tree::chance::between;
use crate::prop::tree::fit::fit_height;
use crate::prop::tree::palette::{LOG_BARK, MOSS, TOADSTOOL_TAN};
use crate::prop::tree::sizes::LOG_HEIGHT;
use crate::prop::tree::timber::{Spot, add_stem, full_ball, resampled};
use crate::shape::{lump, ribbon};

use super::cut_face::{CutFace, Felling, add_cut_face};
use super::stump::{BARK, WOOD_SHARE};

/// Length of the log, in metres: a 4 m butt length, as a trunk is cross-cut for
/// hauling.
const LENGTH: f64 = 4.0;

/// Radius of the log at its butt and at its top end, in metres: a trunk tapers about a
/// centimetre in radius for each metre of its length.
const RADII: (f64, f64) = (0.26, 0.21);

/// How much wider the butt is than the trunk's own taper makes it, as a share, and the
/// length over which that dies away, in metres: what is left of the root flare above
/// the felling cut.
const BUTT_SWELL: (f64, f64) = (0.18, 0.35);

/// How far the log has settled into the ground, as a share of its radius.
const SETTLED: f64 = 0.15;

/// Distance between the log's stations, in metres, up close.
const STATION: f64 = 0.25;

/// Sides of the log from the middle distance on, as it would have up close.
const ROUND_SIDES: usize = 24;

/// How the butt was cut, as it shows on the log: the notch's sloping upper face, a
/// third of the way through, went with the tree; then the hinge's torn fibres, and the
/// flat of the back cut.
const BUTT: Felling = Felling {
  hinge_at: 0.33,
  hinge_half: 0.1,
  tear: 0.04,
  step: 0.0,
  slope: 1.0,
};

/// The share of the top end's radius that has rotted hollow: heart rot, which is why
/// the log was left lying.
const HOLLOW: f64 = 0.38;

/// Where the broken branch stub stands along the log, as a share of its length, how
/// long it is beyond the bark and its radius at its foot, in metres.
const STUB: (f64, f64, f64) = (0.68, 0.36, 0.07);

/// Sides of the branch stub up close: a stem 14 cm through.
const STUB_SIDES: usize = 8;

/// How far the stub leans from upright toward the log's top end, in radians: branches
/// leave a trunk at about 60 degrees to it.
const STUB_LEAN: f64 = 0.5;

/// Cushions of moss on the log.
const MOSS_CUSHIONS: usize = 6;

/// Radius of a cushion of moss, in metres, and its height as a share of its width.
const MOSS_SIZE: (f64, f64) = (0.2, 0.3);

/// How finely a cushion of moss is cut up close: 320 triangles.
const MOSS_CUTS: u32 = 2;

/// Bracket fungi on the log's flank.
const BRACKETS: usize = 4;

/// Where the row of bracket fungi begins along the log, as a share of its length from
/// the butt, and how much of the log's length it runs along: the last quarter, near
/// the rotten top end.
const BRACKET_ROW: (f64, f64) = (0.7, 0.25);

/// How far a bracket stands out from the bark, in metres, and its thickness as a
/// share of that: a hoof-shaped shelf 8 to 14 cm across.
const BRACKET: (f64, f64) = (0.12, 0.28);

/// Length, width and curl of the plate of loose bark hanging from the log, in metres.
const PLATE: (f64, f64, f64) = (0.7, 0.2, 0.09);

/// A fallen log, or `None` for a prop that is not one. It lies along x, butt to the
/// west.
pub(in crate::prop::tree) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  if prop.species != PropSpecies::LogA {
    return None;
  }

  let mut rng = Mulberry32::new(prop.seed());
  let mut model = Model::new();
  let bark = Paint::new(LOG_BARK, Surface::Bark)
    .mottled(BARK_MOTTLE)
    .shaded(BARK_SHADE);
  let height = RADII.0 * (1.0 - SETTLED);
  let radius_at = |share: f64| {
    (RADII.0 + (RADII.1 - RADII.0) * share)
      * (1.0 + BUTT_SWELL.0 * (-share * LENGTH / BUTT_SWELL.1).exp())
  };
  let center_at = |share: f64| Vec3::new(LENGTH * (share - 0.5), height, 0.0);
  let ends = [
    (center_at(0.0), radius_at(0.0)),
    (center_at(1.0), radius_at(1.0)),
  ];
  let near = detail.is_near();
  let sides = if near {
    detail
      .sides(BARK.sides(RADII.0).unwrap_or(ROUND_SIDES))
      .next_multiple_of(2)
  } else {
    detail.sides(ROUND_SIDES)
  };
  let path: Vec<(Vec3, f64)> = if near {
    resampled(&ends, STATION / detail.quality.sqrt())
      .into_iter()
      .map(|(at, _)| (at, radius_at(at.x / LENGTH + 0.5)))
      .collect()
  } else {
    ends.to_vec()
  };
  // A lying log is seen from above and from its side, so a log of few sides is
  // turned half a side off square, where it is as wide seen from above as it is high
  // seen from the side, and its corners stood out until both are the round log's
  // width: lying on a flat, a four-sided log would be a fifth narrower than a
  // six-sided one, and on a corner a fifth higher.
  let half_side = PI / (2.0 * real(sides));

  add_stem(
    &mut model.solid,
    &path,
    sides,
    Vec3::Z.turned_about(Vec3::X, half_side),
    |spot: &Spot| BARK.relief(spot, sides) / half_side.cos(),
    &bark,
  );

  if detail.lod != Lod::Horizon {
    let fell = between(&mut rng, 0.0, TAU);

    // The butt, with the felling cut on it, and the top end, cross-cut and hollow.
    add_cut_face(
      &mut model.solid,
      &CutFace {
        center: center_at(0.0) - Vec3::X * BUTT.tear,
        facing: -Vec3::X,
        across: Vec3::Y * fell.cos() + Vec3::Z * fell.sin(),
        radius: radius_at(0.0) * WOOD_SHARE,
        hollow: 0.0,
        rim: LOG_BARK,
      },
      detail,
      |toward, along| BUTT.stands(toward, along, radius_at(0.0) * WOOD_SHARE),
    );
    add_cut_face(
      &mut model.solid,
      &CutFace {
        center: center_at(1.0) + Vec3::X * END_PROUD,
        facing: Vec3::X,
        across: Vec3::Y,
        radius: radius_at(1.0) * WOOD_SHARE,
        hollow: HOLLOW,
        rim: LOG_BARK,
      },
      detail,
      |_, _| 0.0,
    );
  }

  let (stub_at, stub_length, stub_radius) = STUB;

  // A branch that broke off when the tree came down: a stub ending in a splinter.
  // It is the log's highest point, which the log is fitted to its height by, so it
  // is drawn at every level (with three sides from far off): left out, the log would
  // be fitted by the top of its bark and swell by half.
  let foot = center_at(stub_at);
  let way = Vec3::Y
    .turned_about(Vec3::X, between(&mut rng, -STUB_LEAN, STUB_LEAN))
    .turned_about(Vec3::Z, -STUB_LEAN);
  let end = foot + way * (radius_at(stub_at) + stub_length);
  let splinter = end + way * (stub_radius * 2.0) + way.any_square() * (stub_radius * 0.6);

  add_stem(
    &mut model.solid,
    &[
      (foot, stub_radius * 1.3),
      (end, stub_radius),
      (splinter, 0.0),
    ],
    detail.sides(STUB_SIDES),
    Vec3::Y,
    |_| 1.0,
    &bark,
  );

  if detail.shows(MOSS_SIZE.0 * 2.0) {
    let moss = Paint::new(MOSS, Surface::Plain)
      .shaded(BARK_SHADE)
      .mottled(BARK_MOTTLE);

    for cushion in 0..MOSS_CUSHIONS {
      // Moss lies along the top of a log, where the rain keeps it wet.
      let share = between(&mut rng, 0.08, 0.92);
      let out = Vec3::Y.turned_about(Vec3::X, between(&mut rng, -0.7, 0.7));
      let size = MOSS_SIZE.0 * between(&mut rng, 0.6, 1.0);
      let frame = Frame {
        x: Vec3::X * (size * 1.5),
        y: out * (size * MOSS_SIZE.1),
        z: Vec3::X.cross(out) * size,
        origin: center_at(share) + out * radius_at(share),
      };
      let seed = prop
        .seed()
        .wrapping_add(u32::try_from(cushion).unwrap_or(0));

      model.solid.add(
        &lump(
          full_ball(detail.cuts(MOSS_CUTS)),
          detail.cuts(MOSS_CUTS),
          0.3,
          seed,
        )
        .placed(&frame),
        &moss,
        Shading::Round,
      );
    }
  }

  // A shelf too small to see alone still lightens the end of the log where its row
  // stands, and they are four times the log's own brightness: the row is kept for as
  // long as it shows, each shelf then a cut-down ball. (On the horizon only the log
  // itself is drawn.)
  if detail.lod != Lod::Horizon && detail.shows(BRACKET_ROW.1 * LENGTH) {
    let fungus = Paint::new(TOADSTOOL_TAN, Surface::Plain).shaded(BARK_SHADE);

    for bracket in 0..BRACKETS {
      // Shelves of bracket fungus on one flank, near the rotten end.
      let share = BRACKET_ROW.0 + BRACKET_ROW.1 * real(bracket) / real(BRACKETS);
      let out = Vec3::Z.turned_about(Vec3::X, between(&mut rng, -0.5, 0.3));
      let size = BRACKET.0 * between(&mut rng, 0.6, 1.0);
      let frame = Frame {
        x: Vec3::X * size,
        y: Vec3::Y * (size * BRACKET.1),
        z: out * size,
        origin: center_at(share) + out * radius_at(share),
      };
      let seed = prop
        .seed()
        .wrapping_add(u32::try_from(bracket + MOSS_CUSHIONS).unwrap_or(0));

      model.solid.add(
        &lump(
          full_ball(detail.cuts(MOSS_CUTS)),
          detail.cuts(MOSS_CUTS),
          0.2,
          seed,
        )
        .placed(&frame),
        &fungus,
        Shading::Round,
      );
    }
  }

  if near {
    // A plate of bark come loose along the log's flank, curling away at one end, its
    // grain along the log.
    let (long, wide, curl) = PLATE;
    let out = Vec3::Z.turned_about(Vec3::X, -0.4);
    let strip: Vec<(Vec3, Vec3)> = (0..=PLATE_SPANS)
      .map(|span| {
        let far = real(span) / real(PLATE_SPANS);
        let share = 0.2 + far * long / LENGTH;

        (
          center_at(share) + out * (radius_at(share) * 1.06 + curl * far * far),
          Vec3::X.cross(out) * (wide / 2.0),
        )
      })
      .collect();

    model
      .sheets
      .add(&ribbon(&strip), &bark.along(Vec3::X), Shading::Soft);
  }

  fit_height(&mut model, LOG_HEIGHT);

  Some(model)
}

/// How far the top end's cut face stands beyond the bark's own end, in metres: a few
/// millimetres, so that the two do not fight for the same depth.
const END_PROUD: f64 = 0.004;

/// Spans the plate of loose bark is drawn in, so that its curl is a curve.
const PLATE_SPANS: usize = 4;
