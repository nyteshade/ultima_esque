//! A person's trunk: the tunic over chest, waist and hips, the belt, the neck and the
//! caps of the shoulders.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Shading;

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::sculpt::{NEAR_CUTS, egg, limb, turned};
use super::parts::{BODY, SHOULDERS, SIDES, dyed_cloth, iron, leather, skin};

/// The tunic's chest and waist as turned from the hips up: (radius, height) in metres,
/// before it is widened across the shoulders and flattened front to back. A waist 1.0 m
/// up, a chest at 1.3 m and the shoulders' slope closing in to the neck at 1.55 m.
const TORSO: [(f64, f64); 9] = [
  (0.175, 0.98),
  (0.17, 1.05),
  (0.164, 1.12),
  (0.184, 1.22),
  (0.195, 1.32),
  (0.19, 1.4),
  (0.165, 1.47),
  (0.1, 1.52),
  (0.06, 1.55),
];

/// How much wider than deep the trunk is: it is widened by the first across and
/// narrowed by the second front to back. A man's chest is about 40 cm across and 30 deep.
const TRUNK_STRETCH: Vec3 = Vec3::new(1.12, 1.0, 0.78);

/// The tunic's skirts, from the belt down to mid-thigh, flaring: (radius, height).
const HEM: [(f64, f64); 4] = [(0.222, 0.72), (0.224, 0.76), (0.2, 0.9), (0.175, 1.01)];

/// How the skirts of the tunic are stretched: a little less flattened than the chest, so
/// the thighs swing inside them.
const HEM_STRETCH: Vec3 = Vec3::new(1.08, 1.0, 0.86);

/// The belt: radius, top and bottom heights in metres, as a band round the waist.
const BELT: [(f64, f64); 2] = [(0.18, 1.0), (0.18, 1.048)];

/// The buckle at the front of the belt: middle and half-size in metres.
const BUCKLE_AT: Vec3 = Vec3::new(0.0, 1.024, 0.142);
/// See [`BUCKLE_AT`].
const BUCKLE: Vec3 = Vec3::new(0.022, 0.02, 0.008);

/// The neck, from where it leaves the trunk to under the jaw: (point, radius).
const NECK: [(Vec3, f64); 2] = [
  (Vec3::new(0.0, 1.5, -0.012), 0.058),
  (Vec3::new(0.0, 1.635, 0.0), 0.052),
];

/// Each shoulder's cap of muscle under the sleeve: middle (on the figure's +x side) and
/// half-size, in metres.
const SHOULDER_CAP_AT: Vec3 = Vec3::new(0.226, 1.462, 0.0);
/// See [`SHOULDER_CAP_AT`].
const SHOULDER_CAP: Vec3 = Vec3::new(0.058, 0.056, 0.062);

/// Sides round the trunk up close: enough that its outline reads as smooth at a pace.
const TRUNK_SIDES: usize = 28;

/// Sides round the neck up close.
const NECK_SIDES: usize = 14;

/// The trunk, belt and neck on the body, and each shoulder's cap on its shoulder.
pub(super) fn add_trunk(mesh: &mut LifeMesh, detail: &Detail) {
  let tunic = Hung::on(BODY).dyed(Dye::Tunic);
  let round = Shading::Round;

  mesh.add(
    &turned(detail, &TORSO, TRUNK_SIDES, TRUNK_STRETCH, Vec3::ZERO),
    &dyed_cloth(),
    round,
    tunic,
  );
  mesh.add(
    &turned(detail, &HEM, TRUNK_SIDES, HEM_STRETCH, Vec3::ZERO),
    &dyed_cloth(),
    round,
    tunic,
  );
  mesh.add(
    &turned(detail, &BELT, TRUNK_SIDES, TRUNK_STRETCH, Vec3::ZERO),
    &leather(),
    Shading::Soft,
    Hung::on(BODY),
  );

  if detail.shows(BUCKLE.x * 2.0) {
    mesh.add(
      &egg(detail, BUCKLE_AT, BUCKLE, NEAR_CUTS - 2),
      &iron(),
      Shading::Soft,
      Hung::on(BODY),
    );
  }

  mesh.add(
    &limb(detail, &NECK, NECK_SIDES),
    &skin(),
    round,
    Hung::on(BODY).dyed(Dye::Skin),
  );

  for (shoulder, side) in SHOULDERS.into_iter().zip(SIDES) {
    let at = Vec3::new(
      SHOULDER_CAP_AT.x * side,
      SHOULDER_CAP_AT.y,
      SHOULDER_CAP_AT.z,
    );

    mesh.add(
      &egg(detail, at, SHOULDER_CAP, NEAR_CUTS - 1),
      &dyed_cloth(),
      round,
      Hung::on(shoulder).dyed(Dye::Tunic),
    );
  }
}
