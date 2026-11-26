//! One fixture file written by `tools/fixtures/generate.mjs`.

use crate::fixture_case::FixtureCase;
use crate::js_value::JsValue;
use crate::paths::repository_root;
use serde_json::Value;
use std::fs;

/// Folder of the committed fixtures, from the repository root. Same value as
/// `TRACKED_DIR` in `tools/fixtures/paths.mjs`.
const TRACKED_DIR: &str = "native/fixtures";

/// Folder of the fixtures that depend on the built world, from the repository root. Same
/// value as `UNTRACKED_DIR` in `tools/fixtures/paths.mjs`.
const UNTRACKED_DIR: &str = "build/fixtures";

/// How many differing cases a failure prints in full before it only counts them.
const SHOWN_MISMATCHES: usize = 5;

/// A parsed fixture file: groups of recorded calls, and any extra data they need.
#[derive(Debug)]
pub struct Fixture {
  /// The file's name without `.json`, for messages.
  name: String,
  /// The whole parsed file.
  document: Value,
}

#[expect(
  clippy::panic,
  clippy::expect_used,
  clippy::missing_panics_doc,
  reason = "a helper only tests call: a panic here is the test failing, as it is in tests/"
)]
impl Fixture {
  /// Reads `native/fixtures/<name>.json`: a committed fixture, which depends only on the
  /// rule modules.
  pub fn tracked(name: &str) -> Self {
    Self::read(TRACKED_DIR, name)
  }

  /// Reads `build/fixtures/<name>.json`: a fixture that depends on the built world and,
  /// like it, is not committed.
  pub fn untracked(name: &str) -> Self {
    Self::read(UNTRACKED_DIR, name)
  }

  /// Reads `<folder>/<name>.json`, the folder given from the repository root.
  fn read(folder: &str, name: &str) -> Self {
    let path = repository_root().join(folder).join(format!("{name}.json"));
    let text = fs::read_to_string(&path)
      .unwrap_or_else(|error| panic!("{}: {error}. Run \"npm run fixtures\".", path.display()));
    let document = serde_json::from_str(&text)
      .unwrap_or_else(|error| panic!("{} is not JSON: {error}", path.display()));

    Self {
      name: name.to_owned(),
      document,
    }
  }

  /// A top-level entry other than the groups, such as a grid the rule was run over.
  pub fn extra(&self, key: &str) -> JsValue {
    JsValue::from_json(&self.document[key])
  }

  /// The names of every group in the file, sorted by name.
  pub fn group_names(&self) -> Vec<&str> {
    self.document["groups"]
      .as_object()
      .expect("a groups object")
      .keys()
      .map(String::as_str)
      .collect()
  }

  /// Runs a Rust port over every recorded call of one group and requires the JavaScript
  /// answer each time, bit for bit. Also requires the group to hold exactly `expected`
  /// calls, so a fixture that lost its cases cannot pass.
  pub fn check(&self, group: &str, expected: usize, port: impl Fn(&[JsValue]) -> JsValue) {
    self.check_by(group, expected, port, JsValue::same_as);
  }

  /// The same as [`Fixture::check`] for a rule that calls `Math.sin` or `Math.cos`,
  /// which V8 and Rust round differently: every number must be within the one tolerance
  /// in `closeness.rs`, and everything else must still be exactly the same.
  pub fn check_close(&self, group: &str, expected: usize, port: impl Fn(&[JsValue]) -> JsValue) {
    self.check_by(group, expected, port, JsValue::close_to);
  }

  /// Runs a port over one group and requires `agree` of each JavaScript answer and the
  /// port's, and `expected` calls in all.
  fn check_by(
    &self,
    group: &str,
    expected: usize,
    port: impl Fn(&[JsValue]) -> JsValue,
    agree: fn(&JsValue, &JsValue) -> bool,
  ) {
    let cases = self.cases(group);
    let mismatches: Vec<String> = cases
      .iter()
      .filter_map(|case| {
        let answer = port(&case.args);

        (!agree(&case.result, &answer)).then(|| {
          format!(
            "  {group}{:?}\n    JavaScript: {:?}\n    Rust:       {answer:?}",
            case.args, case.result
          )
        })
      })
      .collect();

    assert_eq!(
      cases.len(),
      expected,
      "{}.json: cases in group {group}",
      self.name
    );
    assert!(
      mismatches.is_empty(),
      "{}.json: {} of {} {group} cases differ from JavaScript. First {}:\n{}",
      self.name,
      mismatches.len(),
      cases.len(),
      mismatches.len().min(SHOWN_MISMATCHES),
      mismatches[..mismatches.len().min(SHOWN_MISMATCHES)].join("\n"),
    );
  }

  /// Every recorded call of one group.
  fn cases(&self, group: &str) -> Vec<FixtureCase> {
    self.document["groups"][group]
      .as_array()
      .unwrap_or_else(|| panic!("{}.json has no group {group}", self.name))
      .iter()
      .map(|case| FixtureCase {
        args: JsValue::from_json(&case["args"]).list().to_vec(),
        result: JsValue::from_json(&case["result"]),
      })
      .collect()
  }
}
