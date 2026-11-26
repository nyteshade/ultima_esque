//! One call recorded in a fixture.

use crate::js_value::JsValue;

/// What a JavaScript rule was called with and what it answered.
#[derive(Debug, Clone)]
pub(crate) struct FixtureCase {
  /// The arguments, in order.
  pub(crate) args: Vec<JsValue>,
  /// The answer.
  pub(crate) result: JsValue,
}
