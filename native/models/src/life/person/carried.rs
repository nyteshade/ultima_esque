//! What a person carries, each a piece some have and others not: a traveller's satchel
//! and belt lantern, a hoe, a lantern in the hand, a fishing rod and a spear.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::shape::{bevel_block, cone, frustum};

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::life_piece::LifePiece;
use super::super::sculpt::limb;
use super::parts::{BODY, ELBOWS, ash_wood, iron, leather};

/// The satchel on the left hip and its flap: middle and size in metres. Same places and
/// sizes as the satchel and flap `createAvatar` hangs from the belt in avatar.js.
const SATCHEL_AT: Vec3 = Vec3::new(-0.25, 0.9, 0.02);
/// See [`SATCHEL_AT`].
const SATCHEL: [f64; 3] = [0.1, 0.22, 0.26];
/// See [`SATCHEL_AT`].
const FLAP_AT: Vec3 = Vec3::new(-0.25, 0.98, 0.02);
/// See [`SATCHEL_AT`].
const FLAP: [f64; 3] = [0.11, 0.1, 0.28];
/// How much the satchel's edges are rounded, in metres.
const SATCHEL_BEVEL: f64 = 0.02;

/// The satchel's strap, from the right shoulder across the chest to the left hip, and
/// across the back: (point, radius).
const STRAP_FRONT: [(Vec3, f64); 3] = [
  (Vec3::new(0.16, 1.47, 0.04), 0.011),
  (Vec3::new(0.0, 1.28, 0.16), 0.011),
  (Vec3::new(-0.21, 1.02, 0.13), 0.011),
];
/// See [`STRAP_FRONT`].
const STRAP_BACK: [(Vec3, f64); 3] = [
  (Vec3::new(0.16, 1.47, -0.04), 0.011),
  (Vec3::new(0.0, 1.28, -0.155), 0.011),
  (Vec3::new(-0.21, 1.02, -0.12), 0.011),
];

/// The lantern on the right hip: the middle of its glass, the glass's half-size, and
/// the cap over it. Same place as avatar.js's lantern.
const BELT_LANTERN_AT: Vec3 = Vec3::new(0.25, 0.86, 0.06);
/// A lantern's glass: half its width and height.
const LANTERN_GLASS: (f64, f64) = (0.045, 0.07);
/// A lantern's cap over the glass and its base under it: radius and height, the cap a
/// four-sided point as in avatar.js.
const LANTERN_CAP: (f64, f64) = (0.075, 0.05);
/// See [`LANTERN_CAP`].
const LANTERN_BASE: (f64, f64) = (0.058, 0.016);
/// The four posts of a lantern's frame: their thickness as a radius.
const LANTERN_POST: f64 = 0.006;

/// Where a carried thing sits in a closed hand, in metres: in front of the palm's face,
/// where the hand's own grip (`hand.rs`) puts a shaft. The hand hangs at x = 0.25 and its
/// palm faces the body, so the shaft lies 3 cm in from that.
const GRIP: (f64, f64) = (0.22, 0.006);

/// The lantern carried in the right hand: where its glass hangs below the hand, and the
/// bail it hangs by, from the grip down to the glass.
const HAND_LANTERN_AT: Vec3 = Vec3::new(GRIP.0, 0.66, GRIP.1);
/// See [`HAND_LANTERN_AT`].
const BAIL: [(Vec3, f64); 2] = [
  (Vec3::new(GRIP.0, 0.82, GRIP.1), 0.004),
  (Vec3::new(GRIP.0, 0.74, GRIP.1), 0.004),
];

/// The hoe: the shaft from the top, held near the chest, down to the blade on the
/// ground before the feet; and the blade's size. The browser's hoe is a bare pole 1.5 m
/// long (`HOE` in farmhand-work.js); this one is 1.35 m with an iron blade, held in both
/// hands as the game poses a farmhand's arms.
const HOE_SHAFT: [(Vec3, f64); 2] = [
  (Vec3::new(0.2, 1.25, 0.2), 0.017),
  (Vec3::new(0.2, 0.2, 1.05), 0.016),
];
/// See [`HOE_SHAFT`].
const HOE_BLADE_AT: Vec3 = Vec3::new(0.2, 0.15, 1.08);
/// See [`HOE_SHAFT`].
const HOE_BLADE: [f64; 3] = [0.18, 0.11, 0.012];

/// The fishing rod from the right hand forward and up over the water, tapering, and its
/// line.
const ROD: [(Vec3, f64); 3] = [
  (Vec3::new(GRIP.0, 0.8, GRIP.1), 0.014),
  (Vec3::new(0.24, 1.5, 1.2), 0.009),
  (Vec3::new(0.25, 2.05, 2.6), 0.004),
];
/// See [`ROD`].
const LINE: [(Vec3, f64); 2] = [
  (Vec3::new(0.25, 2.05, 2.6), 0.0015),
  (Vec3::new(0.25, 0.6, 2.75), 0.0015),
];

/// The spear held upright in the right hand: its shaft and its iron head.
const SPEAR_SHAFT: [(Vec3, f64); 2] = [
  (Vec3::new(GRIP.0, 0.08, GRIP.1), 0.016),
  (Vec3::new(GRIP.0, 2.15, GRIP.1), 0.014),
];
/// See [`SPEAR_SHAFT`].
const SPEAR_HEAD: (f64, f64) = (0.03, 0.24);

/// The leather of a traveller's kit, as sRGB bytes: lighter than boots.
const KIT_LEATHER: [u8; 3] = [0x6a, 0x4a, 0x32];

/// Sides round a thin round thing up close: a strap, a shaft.
const THIN_SIDES: usize = 8;

/// The satchel, its strap and the belt lantern; the hoe; the hand lantern; the rod; the
/// spear.
pub(super) fn add_carried(mesh: &mut LifeMesh, detail: &Detail) {
  // A satchel, a lantern and a tool are smaller than a pixel on the horizon: they are
  // built only where they can be seen.
  if !detail.shows(SATCHEL[2]) {
    return;
  }

  let kit = Hung::on(BODY).of(LifePiece::Kit);
  let kit_leather = Paint::new(KIT_LEATHER, Surface::Plain);
  let [width, height, depth] = SATCHEL;

  mesh.add(
    &bevel_block(width, height, depth, SATCHEL_BEVEL)
      .moved(SATCHEL_AT - Vec3::new(0.0, height / 2.0, 0.0)),
    &kit_leather,
    Shading::Soft,
    kit,
  );

  let [width, height, depth] = FLAP;

  mesh.add(
    &bevel_block(width, height, depth, SATCHEL_BEVEL)
      .moved(FLAP_AT - Vec3::new(0.0, height / 2.0, 0.0)),
    &kit_leather,
    Shading::Soft,
    kit,
  );

  for strap in [&STRAP_FRONT, &STRAP_BACK] {
    mesh.add(
      &limb(detail, strap, THIN_SIDES),
      &leather(),
      Shading::Round,
      kit,
    );
  }

  add_lantern(mesh, detail, BELT_LANTERN_AT, kit);

  let hoe = Hung::on(BODY).of(LifePiece::Hoe);

  mesh.add(
    &limb(detail, &HOE_SHAFT, THIN_SIDES),
    &ash_wood(),
    Shading::Round,
    hoe,
  );

  let [width, height, depth] = HOE_BLADE;

  mesh.add(
    &bevel_block(width, height, depth, depth / 2.0)
      .moved(HOE_BLADE_AT - Vec3::new(0.0, height / 2.0, 0.0)),
    &iron(),
    Shading::Soft,
    hoe,
  );

  let right_hand = ELBOWS[1];
  let carried = Hung::on(right_hand).of(LifePiece::Lantern);

  mesh.add(
    &limb(detail, &BAIL, THIN_SIDES),
    &iron(),
    Shading::Round,
    carried,
  );
  add_lantern(mesh, detail, HAND_LANTERN_AT, carried);

  let rod = Hung::on(right_hand).of(LifePiece::Rod);

  mesh.add(
    &limb(detail, &ROD, THIN_SIDES),
    &ash_wood(),
    Shading::Round,
    rod,
  );

  if detail.is_near() {
    mesh.add(
      &limb(detail, &LINE, THIN_SIDES / 2),
      &iron(),
      Shading::Round,
      rod,
    );
  }

  let spear = Hung::on(right_hand).of(LifePiece::Spear);
  let [(_, _), (top, _)] = SPEAR_SHAFT;

  mesh.add(
    &limb(detail, &SPEAR_SHAFT, THIN_SIDES),
    &ash_wood(),
    Shading::Round,
    spear,
  );
  mesh.add(
    &cone(SPEAR_HEAD.0, SPEAR_HEAD.1, detail.sides(THIN_SIDES / 2)).moved(top),
    &iron(),
    Shading::Soft,
    spear,
  );
}

/// A lantern whose glass's middle is at `at`, hung as `hung` says: a glass that glows by
/// the lantern dye, its frame's four posts, its base and its pointed cap.
fn add_lantern(mesh: &mut LifeMesh, detail: &Detail, at: Vec3, hung: Hung) {
  let (half_width, half_height) = LANTERN_GLASS;

  mesh.add(
    &bevel_block(
      half_width * 2.0,
      half_height * 2.0,
      half_width * 2.0,
      LANTERN_POST,
    )
    .moved(at - Vec3::new(0.0, half_height, 0.0)),
    &Paint::linear([1.0, 1.0, 1.0], Surface::Glow),
    Shading::Flat,
    hung.dyed(Dye::Accent),
  );

  if detail.shows(LANTERN_POST * 2.0) {
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
      let corner = at + Vec3::new(x * half_width, 0.0, z * half_width);

      mesh.add(
        &limb(
          detail,
          &[
            (corner - Vec3::new(0.0, half_height, 0.0), LANTERN_POST),
            (corner + Vec3::new(0.0, half_height, 0.0), LANTERN_POST),
          ],
          THIN_SIDES / 2,
        ),
        &iron(),
        Shading::Soft,
        hung,
      );
    }
  }

  mesh.add(
    &frustum(LANTERN_BASE.0, LANTERN_BASE.0, LANTERN_BASE.1, 4).placed(
      &crate::math::Frame::IDENTITY
        .turned_y(std::f64::consts::FRAC_PI_4)
        .moved(at - Vec3::new(0.0, half_height + LANTERN_BASE.1, 0.0)),
    ),
    &iron(),
    Shading::Flat,
    hung,
  );
  mesh.add(
    &cone(LANTERN_CAP.0, LANTERN_CAP.1, 4).placed(
      &crate::math::Frame::IDENTITY
        .turned_y(std::f64::consts::FRAC_PI_4)
        .moved(at + Vec3::new(0.0, half_height, 0.0)),
    ),
    &iron(),
    Shading::Flat,
    hung,
  );
}
