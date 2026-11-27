//! A four-footed animal's body: the barrel, the masses of the shoulders and haunches,
//! the belly, a hump or a fleece or a shaggy skirt, the tail, and a mule's pack.

use std::f64::consts::FRAC_PI_2;

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::shape::{bevel_block, lathe};

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::life_piece::LifePiece;
use super::super::sculpt::{NEAR_CUTS, egg, limb};
use super::bones::{BODY, TAIL, tail_root};
use super::build::Build;
use super::coat::{DARK, coat, underparts};

/// The barrel along its length: (share of its fullest radius, place along it as a share
/// of its length, rump first). Full from the flank to the chest, rounding off at the
/// rump and the breast.
const BARREL: [(f64, f64); 10] = [
  (0.0, -0.5),
  (0.45, -0.475),
  (0.78, -0.41),
  (0.95, -0.29),
  (1.0, -0.1),
  (1.0, 0.1),
  (0.96, 0.27),
  (0.84, 0.39),
  (0.56, 0.47),
  (0.0, 0.5),
];

/// The masses on the body, each (middle, half-size) as shares of the body's half-width,
/// half-depth and length: the shoulders, the haunches, the withers' ridge.
const SHOULDER_MASS: [f64; 6] = [0.6, 0.0, 0.3, 0.46, 0.66, 0.17];
/// See [`SHOULDER_MASS`].
const HAUNCH_MASS: [f64; 6] = [0.56, 0.02, -0.3, 0.5, 0.7, 0.19];
/// See [`SHOULDER_MASS`].
const WITHERS_RIDGE: [f64; 6] = [0.0, 0.62, 0.27, 0.4, 0.4, 0.22];
/// See [`SHOULDER_MASS`]: the belly, in the colour of the underparts.
const BELLY: [f64; 6] = [0.0, -0.42, 0.0, 0.8, 0.58, 0.35];
/// See [`SHOULDER_MASS`]: a camel's hump.
const HUMP: [f64; 6] = [0.0, 0.95, -0.03, 0.68, 0.78, 0.25];
/// See [`SHOULDER_MASS`]: the skirt of long hair a musk ox wears.
const SKIRT_OF_HAIR: [f64; 6] = [0.0, -0.45, 0.0, 1.06, 1.05, 0.44];

/// How far a fleece or a shaggy coat stands out of round, as a share of its size.
const WOOLLY: f64 = 0.07;
/// Seed of a fleece's lumps. Any fixed number serves.
const WOOL_SEED: u32 = 0x666c_6565;

/// A tail that hangs: how far back of straight down it hangs at its tip, as a share of
/// its length, and the share of its root's radius it narrows to.
const TAIL_BACK: f64 = 0.12;
/// See [`TAIL_BACK`].
const TAIL_TIP: f64 = 0.45;
/// A switch at the end of a tail: its half-width and its length as a share of the tail's.
const SWITCH: (f64, f64) = (0.045, 0.22);

/// A pack: each pannier's size and how far out of the body's side it hangs; the bundle
/// across the top, its half-length and radius; the canvas they are made of. The canvas is
/// the browser mule's pack, `#a8935e`.
const PANNIER: [f64; 3] = [0.2, 0.42, 0.62];
/// See [`PANNIER`].
const PANNIER_OUT: f64 = 0.11;
/// See [`PANNIER`].
const BUNDLE: (f64, f64) = (0.34, 0.12);
/// See [`PANNIER`].
const CANVAS: [u8; 3] = [0xa8, 0x93, 0x5e];

/// Sides round the barrel up close.
const BARREL_SIDES: usize = 32;

/// Sides round a tail up close.
const TAIL_SIDES: usize = 10;

/// An egg on the body at (middle, half-size) given as shares of `build`'s measures.
fn mass(detail: &Detail, build: &Build, shares: [f64; 6], side: f64) -> crate::shape::Shape {
  let [x, y, z, width, depth, length] = shares;

  egg(
    detail,
    Vec3::new(
      x * build.half_width * side,
      build.body_height() + y * build.half_depth,
      z * build.length,
    ),
    Vec3::new(
      width * build.half_width,
      depth * build.half_depth,
      length * build.length,
    ),
    NEAR_CUTS - 1,
  )
}

/// The body, its masses and its tail.
pub(super) fn add_body(mesh: &mut LifeMesh, detail: &Detail, build: &Build) {
  let profile: Vec<(f64, f64)> = BARREL
    .iter()
    .map(|&(radius, along)| (radius, along * build.length))
    .collect();
  let mut barrel = lathe(&profile, detail.sides(BARREL_SIDES)).placed(
    &Frame::IDENTITY
      .turned_about(Vec3::X, FRAC_PI_2)
      .scaled(Vec3::new(build.half_width, build.half_depth, 1.0))
      .moved(Vec3::new(0.0, build.body_height(), 0.0)),
  );
  let center = Vec3::new(0.0, build.body_height(), 0.0);
  let coat_hung = Hung::on(BODY).dyed(Dye::Skin);

  if build.fleece {
    barrel = barrel.roughened(center, WOOLLY, WOOL_SEED);
  }

  mesh.add(&barrel, &coat(), Shading::Round, coat_hung);

  for side in [-1.0, 1.0] {
    mesh.add(
      &mass(detail, build, SHOULDER_MASS, side),
      &coat(),
      Shading::Round,
      coat_hung,
    );
    mesh.add(
      &mass(detail, build, HAUNCH_MASS, side),
      &coat(),
      Shading::Round,
      coat_hung,
    );
  }

  mesh.add(
    &mass(detail, build, WITHERS_RIDGE, 1.0),
    &coat(),
    Shading::Round,
    coat_hung,
  );
  mesh.add(
    &mass(detail, build, BELLY, 1.0),
    &underparts(),
    Shading::Round,
    Hung::on(BODY).dyed(Dye::Hair),
  );

  if build.hump {
    mesh.add(
      &mass(detail, build, HUMP, 1.0),
      &coat(),
      Shading::Round,
      coat_hung,
    );
  }

  if build.shaggy {
    mesh.add(
      &mass(detail, build, SKIRT_OF_HAIR, 1.0).roughened(center, WOOLLY, WOOL_SEED),
      &coat(),
      Shading::Round,
      coat_hung,
    );
  }

  add_tail(mesh, detail, build);
  add_pack(mesh, detail, build);
}

/// The tail on its own bone, hanging from the rump.
fn add_tail(mesh: &mut LifeMesh, detail: &Detail, build: &Build) {
  let (length, radius, switch) = build.tail;
  let root = tail_root(build);
  let tip = root + Vec3::new(0.0, -length, -length * TAIL_BACK);
  let middle = root.lerp(tip, 0.5) + Vec3::new(0.0, 0.0, -length * TAIL_BACK);

  mesh.add(
    &limb(
      detail,
      &[
        (root, radius),
        (middle, radius * (1.0 + TAIL_TIP) / 2.0),
        (tip, radius * TAIL_TIP),
      ],
      TAIL_SIDES,
    ),
    &coat(),
    Shading::Round,
    Hung::on(TAIL).dyed(Dye::Skin),
  );

  if switch && detail.shows(SWITCH.0) {
    let (half_width, share) = SWITCH;

    mesh.add(
      &egg(
        detail,
        tip,
        Vec3::new(half_width, length * share, half_width),
        NEAR_CUTS - 2,
      ),
      &Paint::new(DARK, Surface::Cloth),
      Shading::Round,
      Hung::on(TAIL),
    );
  }
}

/// A mule's pack: a pannier on each side and a bundle across its back.
fn add_pack(mesh: &mut LifeMesh, detail: &Detail, build: &Build) {
  let pack = Hung::on(BODY).of(LifePiece::Pack);
  let canvas = Paint::new(CANVAS, Surface::Cloth).shaded(0.25);
  let [width, height, length] = PANNIER;
  let back = build.body_height() + build.half_depth;

  for side in [-1.0, 1.0] {
    mesh.add(
      &bevel_block(width, height, length, width / 4.0).moved(Vec3::new(
        side * (build.half_width + PANNIER_OUT),
        back - height,
        0.0,
      )),
      &canvas,
      Shading::Soft,
      pack,
    );
  }

  let (half, radius) = BUNDLE;
  let top = Vec3::new(0.0, back + radius * 0.7, 0.0);

  mesh.add(
    &limb(
      detail,
      &[
        (top - Vec3::new(half, 0.0, 0.0), radius),
        (top + Vec3::new(half, 0.0, 0.0), radius),
      ],
      TAIL_SIDES,
    ),
    &canvas,
    Shading::Round,
    pack,
  );
}
