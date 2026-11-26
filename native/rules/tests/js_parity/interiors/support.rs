//! What the tests of this folder share: turning the ports' answers into the shape the
//! fixtures hold, and reading the fixtures' inputs.

use fixture_support::JsValue;
use rules::RulesError;
use rules::interiors::climate::Climate;
use rules::interiors::furnishing::Point;
use std::collections::BTreeMap;

/// An object with these entries, leaving out the ones that are `None`: an entry the
/// JavaScript left out, or held as `undefined`, is not in the fixture either.
pub(super) fn object(entries: Vec<(&str, Option<JsValue>)>) -> JsValue {
  JsValue::Object(
    entries
      .into_iter()
      .filter_map(|(key, value)| value.map(|value| (key.to_owned(), value)))
      .collect::<BTreeMap<_, _>>(),
  )
}

/// An answer as the fixture holds one, or the refusal as the JavaScript's `RangeError`
/// is recorded: its name and its words.
pub(super) fn range_refusal<T>(
  answer: Result<T, RulesError>,
  written: impl Fn(T) -> JsValue,
) -> JsValue {
  match answer {
    Ok(value) => written(value),
    Err(refusal) => JsValue::object([
      ("throws", "RangeError".into()),
      ("message", refusal.to_string().as_str().into()),
    ]),
  }
}

/// A list of numbers.
pub(super) fn numbers(values: &[f64]) -> JsValue {
  values.iter().copied().map(JsValue::from).collect()
}

/// A point as `{ x, y, z }`.
pub(super) fn point(point: Point) -> JsValue {
  JsValue::object([
    ("x", point.x.into()),
    ("y", point.y.into()),
    ("z", point.z.into()),
  ])
}

/// A place on the floor as `{ x, z }`.
pub(super) fn spot(at: (f64, f64)) -> JsValue {
  JsValue::object([("x", at.0.into()), ("z", at.1.into())])
}

/// The point a fixture holds as `{ x, y, z }`.
pub(super) fn read_point(value: &JsValue) -> Point {
  Point::new(
    value.field("x").number(),
    value.field("y").number(),
    value.field("z").number(),
  )
}

/// The climate a fixture names, or `None` where it gives none.
pub(super) fn read_climate(value: &JsValue) -> Option<Climate> {
  (!value.is_missing()).then(|| {
    [
      Climate::Temperate,
      Climate::Arid,
      Climate::Boreal,
      Climate::Cold,
      Climate::Tropic,
    ]
    .into_iter()
    .find(|climate| climate.id() == value.text())
    .unwrap_or_else(|| panic!("{value:?} is no climate"))
  })
}

/// A number the fixture may leave out.
pub(super) fn maybe_number(value: Option<&JsValue>) -> Option<f64> {
  value
    .filter(|value| !value.is_missing())
    .map(JsValue::number)
}

/// A string from a fixture, kept for the rest of the test run: the plans hold their
/// colours and labels as `&'static str`.
pub(super) fn kept(value: &JsValue) -> &'static str {
  Box::leak(value.text().to_owned().into_boxed_str())
}

/// The boxes of a made-up yard, each `[x, z, half width, half depth]`, as the `blocked`
/// of `boxedYard` in `tools/fixtures/plan-facts.mjs`.
pub(super) fn boxed_yard(
  half_w: f64,
  half_d: f64,
  boxes: &JsValue,
) -> impl Fn(f64, f64) -> bool + use<> {
  let boxes: Vec<[f64; 4]> = boxes
    .list()
    .iter()
    .map(|each| {
      let each = each.list();

      [
        each[0].number(),
        each[1].number(),
        each[2].number(),
        each[3].number(),
      ]
    })
    .collect();

  move |x, z| {
    x.abs() > half_w
      || z.abs() > half_d
      || boxes
        .iter()
        .any(|[bx, bz, hw, hd]| (x - bx).abs() < *hw && (z - bz).abs() < *hd)
  }
}
