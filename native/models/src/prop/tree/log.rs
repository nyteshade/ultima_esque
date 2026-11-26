//! The fallen log.

use world::rng::Mulberry32;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::real;
use crate::prop::prop::Prop;
use crate::prop::species::PropSpecies;
use crate::shape::{Station, lump, sweep, tube};

use super::broadleaf::{BARK_MOTTLE, BARK_SHADE};
use super::chance::between;
use super::cut_face::add_cut_face;
use super::fit::fit_height;
use super::palette::{LOG_BARK, MOSS};
use super::sizes::LOG_HEIGHT;
use super::wood::{TRUNK_SIDES, rough_bark, trunk_outline};

/// Length of the log, in metres: a 4 m butt length, as a trunk is cross-cut for
/// hauling. (The browser version's was 3.2 m.)
const LENGTH: f64 = 4.0;

/// Radius of the log at its thick end and at its thin end, in metres. Same values as
/// `fallenLog` in `renderer/models/props/deadwood.js`.
const RADII: (f64, f64) = (0.26, 0.2);

/// How far the log has settled into the ground, as a share of its radius.
const SETTLED: f64 = 0.15;

/// Spans the log is drawn in up close, so its bark's roughness has something to move.
const SPANS: usize = 10;

/// Where the branch stub stands along the log, as a share of its length from the
/// middle. Same value as in `fallenLog`.
const STUB_AT: f64 = 0.2;

/// Length of the branch stub beyond the bark, in metres. The browser version's stub is
/// 0.6 m from the log's middle; this is that less the log's radius.
const STUB_LENGTH: f64 = 0.34;

/// Radius of the branch stub at its foot and at its broken end, in metres. Same values
/// as in `fallenLog`.
const STUB_RADII: (f64, f64) = (0.08, 0.05);

/// How far the stub leans from upright, in radians. Same value as in `fallenLog`.
const STUB_LEAN: f64 = 0.5;

/// Cushions of moss on the log.
const MOSS_CUSHIONS: usize = 4;

/// Radius of a cushion of moss, in metres. Same value as in `fallenLog`.
const MOSS_RADIUS: f64 = 0.22;

/// Height of a cushion of moss as a share of its width. Same value as in `fallenLog`.
const MOSS_FLAT: f64 = 0.4;

/// A fallen log, or `None` for a prop that is not one. It lies along x.
pub(super) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  if prop.species != PropSpecies::LogA {
    return None;
  }

  let mut rng = Mulberry32::new(prop.seed());
  let mut model = Model::new();
  let spans = detail.bands(SPANS);
  let axis_height = RADII.0 * (1.0 - SETTLED);
  let bark = Paint::new(LOG_BARK, Surface::Bark)
    .mottled(BARK_MOTTLE)
    .shaded(BARK_SHADE);
  let radius_at = |share: f64| RADII.0 + (RADII.1 - RADII.0) * share;
  let center_at = |share: f64| Vec3::new(LENGTH * (share - 0.5), axis_height, 0.0);
  let stations: Vec<Station> = (0..=spans)
    .map(|span| {
      let share = real(span) / real(spans);

      Station {
        at: center_at(share),
        scale: radius_at(share),
      }
    })
    .collect();
  let turn = between(&mut rng, 0.0, std::f64::consts::TAU);
  let body = sweep(
    &trunk_outline(detail.sides(TRUNK_SIDES), turn),
    &stations,
    Vec3::Y,
    false,
  );

  model.solid.add(
    &rough_bark(body, center_at(0.0), Vec3::X),
    &bark,
    Shading::Soft,
  );
  add_cut_face(&mut model.solid, center_at(0.0), -Vec3::X, RADII.0, detail);
  add_cut_face(&mut model.solid, center_at(1.0), Vec3::X, RADII.1, detail);

  // The stub of a branch, broken off short, with its own pale end.
  let stub_share = 0.5 + STUB_AT * between(&mut rng, 1.0 - STUB_STRAY, 1.0 + STUB_STRAY);
  let stub_way = Vec3::Y
    .turned_about(Vec3::X, between(&mut rng, -STUB_LEAN, STUB_LEAN))
    .turned_about(Vec3::Z, -STUB_LEAN);
  let stub_foot = center_at(stub_share);
  let stub_end = stub_foot + stub_way * (radius_at(stub_share) + STUB_LENGTH);

  if detail.shows(STUB_RADII.0 * 2.0) {
    model.solid.add(
      &tube(
        &[(stub_foot, STUB_RADII.0), (stub_end, STUB_RADII.1)],
        detail.sides(STUB_SIDES),
      ),
      &bark,
      Shading::Soft,
    );
    add_cut_face(&mut model.solid, stub_end, stub_way, STUB_RADII.1, detail);
  }

  if detail.shows(MOSS_RADIUS) {
    let moss = Paint::new(MOSS, Surface::Plain)
      .shaded(BARK_SHADE)
      .mottled(BARK_MOTTLE);

    for cushion in 0..MOSS_CUSHIONS {
      let share = between(&mut rng, MOSS_MARGIN, 1.0 - MOSS_MARGIN);
      let around = between(&mut rng, -MOSS_SPREAD, MOSS_SPREAD);
      let out = Vec3::Y.turned_about(Vec3::X, around);
      let shape = lump(
        MOSS_RADIUS,
        detail.cuts(MOSS_CUTS),
        MOSS_LUMPINESS,
        prop
          .seed()
          .wrapping_add(u32::try_from(cushion).unwrap_or(0)),
      )
      .placed(
        &Frame::IDENTITY
          .scaled(Vec3::new(1.0, MOSS_FLAT, 1.0))
          .then(&Frame::along(
            out,
            center_at(share) + out * radius_at(share),
          )),
      );

      model.solid.add(&shape, &moss, Shading::Round);
    }
  }

  fit_height(&mut model, LOG_HEIGHT);

  Some(model)
}

/// How much the stub's place along the log differs from one log to the next, as a
/// share either way.
const STUB_STRAY: f64 = 0.4;

/// The share of the log's length at each end that moss keeps clear of: the cut ends are
/// too fresh for it.
const MOSS_MARGIN: f64 = 0.08;

/// How finely a cushion of moss is cut up close: 80 triangles.
const MOSS_CUTS: u32 = 1;

/// Sides of the branch stub up close.
const STUB_SIDES: usize = 8;

/// How far round from the top of the log moss grows, in radians either way: it keeps
/// to the damp upper side.
const MOSS_SPREAD: f64 = 0.7;

/// How lumpy a cushion of moss is, as a share of its radius.
const MOSS_LUMPINESS: f64 = 0.25;
