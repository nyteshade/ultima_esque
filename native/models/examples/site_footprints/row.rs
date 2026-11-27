//! One row of the table of site footprints, what can go wrong measuring one, and how a
//! length is rounded and written.

/// The table's precision, in metres: a centimetre.
const PRECISION: f64 = 0.01;

/// The ground one thing covers, in its own frame: metres east (x) and south (z) of its
/// origin, front to the south.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Row {
  /// The model's name as the world's manifest gives it (`town`, `cave`) or, for what a
  /// rule sites beside a settlement, its plain name (`harbour`, `windmill`).
  pub(crate) model: &'static str,
  /// The climate it is built for, or `any`.
  pub(crate) variant: &'static str,
  /// The least and greatest x of anything in it.
  pub(crate) west_east: (f64, f64),
  /// The least and greatest z of anything in it.
  pub(crate) north_south: (f64, f64),
  /// How high its tallest part stands above its ground.
  pub(crate) rise: f64,
  /// For a settlement: the size of the ground it is laid out on, over its wall.
  pub(crate) plan: Option<(f64, f64)>,
  /// For a walled settlement: the wall's thickness and its height.
  pub(crate) wall: Option<(f64, f64)>,
  /// For a walled settlement: where the middle of its gateway is along the south wall
  /// (x), and the gateway's clear width.
  pub(crate) gate: Option<(f64, f64)>,
}

/// What can go wrong measuring a layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Unmeasured(pub(crate) String);

impl std::fmt::Display for Unmeasured {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(&self.0)
  }
}

impl std::error::Error for Unmeasured {}

/// A length rounded to the table's precision.
pub(crate) fn rounded(length: f64) -> f64 {
  let cents = (length / PRECISION).round();

  // No "-0": a zero is written as 0.
  if cents == 0.0 { 0.0 } else { cents * PRECISION }
}

/// A length as the table writes it: metres to the centimetre, with no trailing zeros.
pub(crate) fn written(length: f64) -> String {
  let text = format!("{:.2}", rounded(length));
  let text = text.trim_end_matches('0').trim_end_matches('.');

  if text == "-0" {
    "0".to_owned()
  } else {
    text.to_owned()
  }
}
