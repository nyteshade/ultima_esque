//! The made-up ground the leaf and dust fixtures are run over: a plane.

use fixture_support::JsValue;

/// The ground a fixture's run is over, from the three numbers it gives: the height where
/// east and south are 0, in meters, and how much it rises each meter east and each meter
/// south. The same sum, in the same order, as the case files' `groundAt`.
pub(super) fn plane(ground: &JsValue) -> impl Fn(f64, f64) -> f64 {
  let ground = ground.list();
  let (base, east, south) = (ground[0].number(), ground[1].number(), ground[2].number());

  move |x, z| base + east * x + south * z
}

/// A whole number as the JavaScript number it is in a fixture.
pub(super) fn whole(count: usize) -> JsValue {
  JsValue::from(f64::from(u32::try_from(count).unwrap()))
}
