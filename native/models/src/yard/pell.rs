//! A pell: the hacked post a man-at-arms practises his cuts on, with a wooden waster
//! leaning against it.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::real;

use crate::landmark::kit::{Kit, ROUND_SIDES};
use crate::landmark::palette::{POST_BROWN, TIMBER};

/// Radius and height of the post, in metres: as thick as a man's thigh and as tall
/// as he is, 6 ft, so every cut has its mark from head to knee.
const POST: (f64, f64) = (0.11, 1.85);

/// How many bands the post is cut into up close, to be hacked.
const BANDS: usize = 28;

/// How many places along the stretch of post a ring stands for its thickness is
/// taken at, to draw the ring at their mean.
const SAMPLES: usize = 16;

/// How deep the hacking goes, at most, as a share of the radius: worst at the
/// height of the neck and the flank.
const HACKED: f64 = 0.3;

/// The waster: its length, the width of its blade and its thickness, in metres: an
/// arming sword's 3 ft, in ash.
const WASTER: (f64, f64, f64) = (0.95, 0.045, 0.02);

/// Half the length of the waster's cross, in metres.
const CROSS: f64 = 0.09;

/// Seed of the hacking. Any fixed number serves.
const SEED: u32 = 8_102;

/// Builds the pell.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let (radius, tall) = POST;
  let bands = if kit.is_close() { kit.bands(BANDS) } else { 2 };
  // The post is worn thinnest where the blows land: about two thirds and four fifths
  // of the way up.
  let thickness = |share: f64| {
    let worn =
      (-((share - 0.68) / 0.12).powi(2)).exp() + 0.7 * (-((share - 0.85) / 0.06).powi(2)).exp();

    radius * (1.0 - HACKED * worn.min(1.0))
  };
  // Each ring of the profile is drawn at the mean thickness of the stretch of post it
  // stands for, so that a few bands neither miss the hacked waist nor make it all of
  // the post: the post covers as much at every level.
  let stretch = 1.0 / real(bands);
  let profile: Vec<(f64, f64)> = (0..=bands)
    .map(|band| {
      let share = real(band) / real(bands);
      let mean = (0..SAMPLES)
        .map(|sample| {
          let along = (real(sample) + 0.5) / real(SAMPLES) - 0.5;

          thickness((share + along * stretch).clamp(0.0, 1.0))
        })
        .sum::<f64>()
        / real(SAMPLES);

      (mean, tall * share)
    })
    .collect();
  // Turned as the kit turns a round thing, wider where it has few sides, so that the
  // post is as wide from every side at every level.
  let shape = kit.turned(&profile, ROUND_SIDES + 4);
  let shape = if kit.is_close() {
    shape.roughened(Vec3::Y * (tall / 2.0), 0.02, SEED)
  } else {
    shape
  };

  kit.collide(Collider::round(0.0, 0.0, radius, tall));
  kit.add(
    &shape,
    &Paint::new(POST_BROWN, Surface::Wood).mottled(0.12),
    Shading::Soft,
  );

  if kit.is_horizon() {
    return kit.finish();
  }

  // The waster, its point on the ground and its pommel against the post.
  let ash = Paint::new(TIMBER, Surface::Wood);
  let (long, wide, thick) = WASTER;
  let point = Vec3::new(0.38, 0.0, 0.2);
  let pommel = Vec3::new(radius * 0.9, (long * long - 0.12).max(0.0).sqrt(), 0.06);
  let along = (pommel - point).unit_or(Vec3::Y);
  let guard = point + along * (long * 0.8);

  kit.beam(point, pommel, wide, thick, &ash);

  if kit.is_close() {
    kit.beam(
      guard - Vec3::Z * CROSS,
      guard + Vec3::Z * CROSS,
      thick,
      thick * 1.2,
      &ash,
    );
  }

  kit.finish()
}
