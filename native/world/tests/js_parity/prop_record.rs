//! `world::PropRecord` against `shared/prop-record.mjs`.

use fixture_support::{Fixture, JsValue};
use std::collections::BTreeMap;
use world::{PROP_RECORD_BYTES, PropRecord, WorldError};

/// Cases in the `decodePropRecord` group of `prop-record.json`, as `npm run fixtures`
/// reports them.
const DECODE_CASES: usize = 347;

/// Spells a decoded record the way the JavaScript object is spelled in the fixture.
fn as_js_object(record: PropRecord) -> JsValue {
  JsValue::Object(BTreeMap::from([
    ("model".to_owned(), f64::from(record.model).into()),
    ("localX".to_owned(), record.local_x.into()),
    ("localZ".to_owned(), record.local_z.into()),
    ("rotation".to_owned(), record.rotation.into()),
    ("scale".to_owned(), record.scale.into()),
    ("tint".to_owned(), record.tint.into()),
  ]))
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  let fixture = Fixture::tracked("prop-record");

  assert_eq!(fixture.group_names(), ["decodePropRecord"]);
  assert_eq!(
    usize::try_from(fixture.extra("propRecordBytes").count()).unwrap(),
    PROP_RECORD_BYTES
  );
}

#[test]
fn decode_reads_every_field_of_a_record_as_javascript_does() {
  Fixture::tracked("prop-record").check("decodePropRecord", DECODE_CASES, |args| {
    let bytes: Vec<u8> = args[0].list().iter().map(JsValue::byte).collect();
    let offset = usize::try_from(args[1].count()).unwrap();

    as_js_object(PropRecord::decode(&bytes, offset).unwrap())
  });
}

#[test]
fn decode_refuses_a_record_that_runs_past_the_data() {
  let error = PropRecord::decode(&[0; PROP_RECORD_BYTES], 1).unwrap_err();

  assert!(matches!(
    error,
    WorldError::PropRecordOutOfRange {
      offset: 1,
      available: PROP_RECORD_BYTES
    }
  ));
  assert_eq!(
    error.to_string(),
    "prop record at byte 1 runs past the end of 10 bytes of prop data"
  );
}
