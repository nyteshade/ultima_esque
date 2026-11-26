//! A JavaScript value as the fixtures spell it.

use crate::closeness::{same_bits, within_trig_tolerance};
use serde_json::Value;
use std::collections::BTreeMap;
use world::js_number::to_uint32;

/// What a string from JavaScript starts with in a fixture. Same value as `TEXT_PREFIX`
/// in `tools/fixtures/encode.mjs`.
const TEXT_PREFIX: &str = "str:";

/// An input or an answer from a fixture: a number, a string, `true` or `false`, `null`,
/// `undefined`, a list or an object.
///
/// The spelling is the one in `tools/fixtures/encode.mjs`: plain JSON numbers are exact
/// doubles, the strings `"NaN"`, `"Infinity"`, `"-Infinity"`, `"-0"` and `"undefined"`
/// stand for the values JSON cannot hold, and any other string starts `str:`.
#[derive(Debug, Clone)]
pub enum JsValue {
  /// Any JavaScript number.
  Number(f64),
  /// A string.
  Text(String),
  /// `true` or `false`.
  Bool(bool),
  /// `null`.
  Null,
  /// A missing answer.
  Undefined,
  /// An array or a typed array.
  List(Vec<JsValue>),
  /// A plain object, keys sorted by name.
  Object(BTreeMap<String, JsValue>),
}

#[expect(
  clippy::panic,
  clippy::expect_used,
  clippy::missing_panics_doc,
  reason = "a helper only tests call: a panic here is the test failing, as it is in tests/"
)]
impl JsValue {
  /// Decodes one value from a fixture's JSON.
  pub(crate) fn from_json(json: &Value) -> Self {
    match json {
      Value::Number(number) => Self::Number(number.as_f64().expect("a number that fits f64")),
      Value::String(text) => match text.as_str() {
        "NaN" => Self::Number(f64::NAN),
        "Infinity" => Self::Number(f64::INFINITY),
        "-Infinity" => Self::Number(f64::NEG_INFINITY),
        "-0" => Self::Number(-0.0),
        "undefined" => Self::Undefined,
        other => Self::Text(
          other
            .strip_prefix(TEXT_PREFIX)
            .unwrap_or_else(|| panic!("a fixture value is the unknown string {other:?}"))
            .to_owned(),
        ),
      },
      Value::Bool(flag) => Self::Bool(*flag),
      Value::Null => Self::Null,
      Value::Array(items) => Self::List(items.iter().map(Self::from_json).collect()),
      Value::Object(entries) => Self::Object(
        entries
          .iter()
          .map(|(key, value)| (key.clone(), Self::from_json(value)))
          .collect(),
      ),
    }
  }

  /// The value as a number.
  pub fn number(&self) -> f64 {
    match self {
      Self::Number(number) => *number,
      other => panic!("expected a number, found {other:?}"),
    }
  }

  /// The value as a whole number of zero or more, such as a size or a count.
  pub fn count(&self) -> u32 {
    let number = self.number();
    let count = to_uint32(number);

    assert!(
      f64::from(count).to_bits() == number.to_bits(),
      "{number} is not a count"
    );

    count
  }

  /// The value as one byte.
  pub fn byte(&self) -> u8 {
    u8::try_from(self.count()).expect("a value from 0 to 255")
  }

  /// The value as a `f32`, for numbers that were read out of a `Float32Array`. The
  /// fixture holds each as the double it widens to, so narrowing loses nothing; this
  /// checks that it did not.
  pub fn float32(&self) -> f32 {
    let wide = self.number();
    #[expect(
      clippy::cast_possible_truncation,
      reason = "the value came out of a Float32Array, and the next line checks nothing was lost"
    )]
    let narrow = wide as f32;

    assert!(
      f64::from(narrow).to_bits() == wide.to_bits(),
      "{wide} is not a float32"
    );

    narrow
  }

  /// The value as a string.
  pub fn text(&self) -> &str {
    match self {
      Self::Text(text) => text,
      other => panic!("expected a string, found {other:?}"),
    }
  }

  /// The value as `true` or `false`.
  pub fn boolean(&self) -> bool {
    match self {
      Self::Bool(flag) => *flag,
      other => panic!("expected true or false, found {other:?}"),
    }
  }

  /// Whether the value is `undefined` or `null`: nothing was given.
  pub fn is_missing(&self) -> bool {
    matches!(self, Self::Undefined | Self::Null)
  }

  /// An object with these entries.
  pub fn object<const N: usize>(entries: [(&str, JsValue); N]) -> Self {
    Self::Object(
      entries
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect(),
    )
  }

  /// The value as a list.
  pub fn list(&self) -> &[JsValue] {
    match self {
      Self::List(items) => items,
      other => panic!("expected a list, found {other:?}"),
    }
  }

  /// One entry of the value as an object.
  pub fn field(&self, name: &str) -> &JsValue {
    match self {
      Self::Object(entries) => entries
        .get(name)
        .unwrap_or_else(|| panic!("no entry {name:?}")),
      other => panic!("expected an object, found {other:?}"),
    }
  }

  /// Whether two values are the same down to the last bit. Numbers are compared by
  /// their bits, so `0` and `-0` differ; the one exception is NaN, which JavaScript has
  /// one of and Rust many, so any NaN matches any NaN.
  pub fn same_as(&self, other: &JsValue) -> bool {
    self.agrees_with(other, same_bits)
  }

  /// Whether a port's answer is this JavaScript answer as nearly as sine and cosine
  /// allow: every number within the one tolerance in `closeness.rs`, and everything
  /// that is not a number exactly the same.
  pub fn close_to(&self, rust: &JsValue) -> bool {
    self.agrees_with(rust, within_trig_tolerance)
  }

  /// Whether two values have the same shape, the same text and flags, and numbers that
  /// `numbers_agree` accepts.
  fn agrees_with(&self, other: &JsValue, numbers_agree: fn(f64, f64) -> bool) -> bool {
    match (self, other) {
      (Self::Number(a), Self::Number(b)) => numbers_agree(*a, *b),
      (Self::Text(a), Self::Text(b)) => a == b,
      (Self::Bool(a), Self::Bool(b)) => a == b,
      (Self::Null, Self::Null) | (Self::Undefined, Self::Undefined) => true,
      (Self::List(a), Self::List(b)) => {
        a.len() == b.len()
          && a
            .iter()
            .zip(b)
            .all(|(x, y)| x.agrees_with(y, numbers_agree))
      }
      (Self::Object(a), Self::Object(b)) => {
        a.len() == b.len()
          && a
            .iter()
            .zip(b)
            .all(|((key_a, x), (key_b, y))| key_a == key_b && x.agrees_with(y, numbers_agree))
      }
      _ => false,
    }
  }
}

impl From<f64> for JsValue {
  fn from(number: f64) -> Self {
    Self::Number(number)
  }
}

impl From<u32> for JsValue {
  fn from(number: u32) -> Self {
    Self::Number(f64::from(number))
  }
}

impl From<i32> for JsValue {
  fn from(number: i32) -> Self {
    Self::Number(f64::from(number))
  }
}

impl From<Option<u8>> for JsValue {
  fn from(answer: Option<u8>) -> Self {
    answer.map_or(Self::Undefined, |byte| Self::Number(f64::from(byte)))
  }
}

impl From<bool> for JsValue {
  fn from(flag: bool) -> Self {
    Self::Bool(flag)
  }
}

impl From<&str> for JsValue {
  fn from(text: &str) -> Self {
    Self::Text(text.to_owned())
  }
}

impl FromIterator<JsValue> for JsValue {
  fn from_iter<I: IntoIterator<Item = JsValue>>(items: I) -> Self {
    Self::List(items.into_iter().collect())
  }
}
