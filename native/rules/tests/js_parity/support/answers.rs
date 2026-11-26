//! How a rule's answer is written as the JavaScript value it stands for.

use fixture_support::JsValue;
use rules::{Bystander, RulesError, Spot};

/// The name of the error the JavaScript rules throw where the ports answer a
/// [`RulesError`]: `terrainIdAt` in `renderer/terrain-id-at.js` refusing a place with no
/// terrain to read, and `groundColor` in `renderer/terrain/ground-color.js` refusing a
/// vertex with no materials.
const THROWN: &str = "RangeError";

/// An answer that may be missing, as JavaScript writes it when the rule says `null`.
pub(crate) fn or_null(answer: Option<JsValue>) -> JsValue {
  answer.unwrap_or(JsValue::Null)
}

/// A place, or `null`.
pub(crate) fn spot(answer: Option<Spot>) -> JsValue {
  or_null(answer.map(|spot| JsValue::object([("x", spot.x.into()), ("y", spot.y.into())])))
}

/// One bystander.
pub(crate) fn bystander(person: &Bystander) -> JsValue {
  JsValue::object([
    ("x", person.x.into()),
    ("y", person.y.into()),
    ("key", person.key.into()),
    ("trade", person.trade.id().into()),
  ])
}

/// What `tools/fixtures/thrown.mjs` records where the JavaScript rule throws: the error's
/// name and its words, which the port's own words must be, to the letter.
pub(crate) fn refusal(error: RulesError) -> JsValue {
  JsValue::object([
    ("throws", THROWN.into()),
    ("message", error.to_string().as_str().into()),
  ])
}
