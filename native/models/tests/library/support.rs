//! Helpers shared by the tests.

use models::{Mesh, Model, Paint, Shading, Shape, Surface};

/// A mid grey, for shapes tested bare.
const GREY: [u8; 3] = [0x80, 0x80, 0x80];

/// A bare shape as a mesh, flat-shaded in grey.
pub(crate) fn painted(shape: &Shape) -> Mesh {
  let mut mesh = Mesh::new();

  mesh.add(shape, &Paint::new(GREY, Surface::Plain), Shading::Soft);
  mesh
}

/// Fails with the model's name and its faults unless the solid part is a closed,
/// outward-facing surface and the sheets and moving parts are sound.
pub(crate) fn assert_sound(name: &str, model: &Model) {
  let solid = model.solid.closed_faults();
  let sheets = model.sheets.faults();

  assert!(solid.is_empty(), "{name}: solid mesh faults: {solid:?}");
  assert!(sheets.is_empty(), "{name}: sheet mesh faults: {sheets:?}");

  for (at, part) in model.moving.iter().enumerate() {
    let faults = part.mesh.closed_faults();
    let sheets = part.sheets.faults();

    assert!(
      faults.is_empty(),
      "{name}: moving part {at} faults: {faults:?}"
    );
    assert!(
      sheets.is_empty(),
      "{name}: moving part {at} sheet faults: {sheets:?}"
    );
  }
}

/// A count as a number to do arithmetic with.
#[expect(
  clippy::cast_precision_loss,
  reason = "counts in the tests are far below 2^53"
)]
pub(crate) fn real(count: usize) -> f64 {
  count as f64
}

/// The whole number of steps in a length, rounded down; none for a negative length.
#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "the value is floored and clamped to zero first"
)]
pub(crate) fn whole(value: f64) -> usize {
  value.floor().max(0.0) as usize
}
