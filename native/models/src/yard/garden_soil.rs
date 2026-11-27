//! The ridged soil of a kitchen-garden bed.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::number::real;
use crate::shape::prism;

use crate::landmark::kit::Kit;
use crate::landmark::palette::EARTH;

/// Size of a kitchen-garden bed, in metres: 4.5 m along its rows (x) and 1.5 m across
/// them (z). A bed is made no wider than can be weeded from both sides without
/// treading on it, 4 to 5 ft.
pub(super) const BED: (f64, f64) = (4.5, 1.5);

/// Height of the soil at the top of a ridge and in a furrow between two, in metres:
/// earthed up a hand's breadth.
pub(super) const RIDGE: (f64, f64) = (0.14, 0.05);

/// How far the soil's colour wanders, as a share: clods, wet and dry.
const SOIL_MOTTLE: f64 = 0.12;

/// Where the middle of row number `row` of `rows` lies across the bed, in metres
/// south of its middle.
pub(super) fn row_at(row: usize, rows: usize) -> f64 {
  BED.1 * ((real(row) + 0.5) / real(rows.max(1)) - 0.5)
}

/// Adds the bed's soil, earthed up into `rows` ridges that run along x.
pub(super) fn soil(kit: &mut Kit, rows: usize) {
  let earth = Paint::new(EARTH, Surface::Earth).mottled(SOIL_MOTTLE);
  let rows = rows.max(1);
  let pitch = BED.1 / real(rows);
  let mut ridges = Vec::new();

  for row in 0..rows {
    let middle = row_at(row, rows);

    ridges.push((middle - pitch / 2.0, RIDGE.1));
    ridges.push((middle - pitch / 6.0, RIDGE.0));
    ridges.push((middle + pitch / 6.0, RIDGE.0));
  }

  ridges.push((BED.1 / 2.0, RIDGE.1));

  let mut section = vec![(-BED.1 / 2.0, 0.0)];

  if kit.is_horizon() {
    // On the horizon each ridge is a plain tooth, crest and furrow, its flanks
    // falling as the ridges' do on the whole: a flat top would be lit as no ridged
    // bed is.
    for row in 0..rows {
      let middle = row_at(row, rows);

      section.push((middle - pitch / 2.0, RIDGE.1));
      section.push((middle, RIDGE.0));
    }

    section.push((BED.1 / 2.0, RIDGE.1));
  } else {
    section.extend(ridges);
  }

  section.push((BED.1 / 2.0, 0.0));
  // A prism carried along +x has its side axis along -z; the bed is the same both ways.
  kit.add(
    &prism(
      &section,
      Vec3::X * (-BED.0 / 2.0),
      Vec3::X * (BED.0 / 2.0),
      Vec3::Y,
    ),
    &earth,
    Shading::Soft,
  );
}
