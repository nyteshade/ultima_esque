//! A split log of firewood: a wedge of pale heartwood with bark on its round back.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::number::{index, real};
use crate::shape::{Shape, prism};

use crate::landmark::kit::Kit;

/// Colour of freshly split heartwood. Same value as the log ends in
/// `renderer/interiors/yard/woodpile.js`.
const HEARTWOOD: [u8; 3] = [0xc8, 0xa0, 0x6a];

/// Colour of the bark. Same value as the logs in woodpile.js.
const BARK: [u8; 3] = [0x5a, 0x45, 0x30];

/// The colour of a stack of split wood seen from far off: ends, split faces and bark
/// together.
pub(super) const STACKED: [u8; 3] = [0xc0, 0x99, 0x66];

/// Thickness of the bark, in metres.
const BARK_THICKNESS: f64 = 0.008;

/// How much shorter the bark is than the billet, as a share: it has shrunk back from
/// the sawn ends as the wood dried.
const BARK_SHORT: f64 = 0.98;

/// How many pieces the round back of a quartered log is cut into up close.
const ARC: usize = 4;

/// Adds a quartered log `radius` metres from its heart to its bark and `length`
/// metres long, lying along the placement's z with its heart at the origin and its
/// two split faces along x and y. Its round back is bark at every level: from far off
/// a stack of billets shows their backs as much as their split faces.
pub(super) fn split_log(kit: &mut Kit, radius: f64, length: f64, frame: &Frame, tone: f64) {
  let wood = Paint::new(HEARTWOOD, Surface::Wood).toned(tone);
  let pieces = kit.bands(ARC);
  let fuller = quarter_width(pieces);
  let arc = |reach: f64| {
    (0..=pieces).map(move |piece| {
      let angle = FRAC_PI_2 * real(piece) / real(pieces);

      (reach * fuller * angle.cos(), reach * fuller * angle.sin())
    })
  };
  let mut section = vec![(0.0, 0.0)];
  let (from, to) = (Vec3::Z * (-length / 2.0), Vec3::Z * (length / 2.0));

  section.extend(arc(radius - BARK_THICKNESS));
  kit.place(
    prism(&section, from, to, Vec3::Y),
    frame,
    &wood,
    Shading::Flat,
  );

  let bark = Paint::new(BARK, Surface::Bark).toned(tone);
  let back: Vec<(f64, f64)> = arc(radius).collect();
  let (from, to) = (from * BARK_SHORT, to * BARK_SHORT);

  if kit.shows(BARK_THICKNESS) {
    // Up close the bark is a shell with its own thickness, seen at the billet's ends.
    let mut shell = back;

    shell.extend(
      arc(radius - BARK_THICKNESS)
        .collect::<Vec<_>>()
        .into_iter()
        .rev(),
    );
    kit.place(
      prism(&shell, from, to, Vec3::Y),
      frame,
      &bark,
      Shading::Soft,
    );

    return;
  }

  // Farther off, where its thickness is not seen, the bark is the skin of the round
  // back alone.
  let mut skin = Shape::new();
  let point = |(x, y): (f64, f64), end: Vec3| Vec3::new(x, y, 0.0) + end;

  for (piece, pair) in back.windows(2).enumerate() {
    let (Some(&start), Some(&end)) = (pair.first(), pair.get(1)) else {
      continue;
    };
    let first = index(piece * 4);

    skin.point(point(start, from));
    skin.point(point(end, from));
    skin.point(point(end, to));
    skin.point(point(start, to));
    skin.quad(first, first + 1, first + 2, first + 3);
  }

  kit.sheet_shaded(
    &skin.placed(frame),
    &bark.along(frame.direction(Vec3::Z)),
    Shading::Soft,
  );
}

/// How much farther out to draw the round back of a quarter cut into `pieces` straight
/// pieces, so that its end covers as much as the true quarter circle does: a quarter
/// drawn as one chord is a triangle of half the radius squared against the circle's
/// quarter of pi, and a stack of such billets would show the stack's gaps a third wider.
fn quarter_width(pieces: usize) -> f64 {
  let pieces = real(pieces.max(1));
  let drawn = pieces / 2.0 * (FRAC_PI_2 / pieces).sin();

  (FRAC_PI_2 / 2.0 / drawn).sqrt()
}
