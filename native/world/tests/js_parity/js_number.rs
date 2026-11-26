//! `world::js_number` against JavaScript's own conversions.

use fixture_support::{Fixture, JsValue};
use world::js_number::{
  acos, atan2, cos, element, exp, hypot, hypot3, imul, max, min, number_text, pow, round, sign,
  sin, tan, to_fixed, to_int32, to_uint32,
};

/// Cases per group in `js-number.json`, as `npm run fixtures` reports them.
const CONVERSION_CASES: usize = 113;
/// Cases in the `imul` group.
const IMUL_CASES: usize = 288;
/// Cases in each of the `min` and `max` groups.
const PAIR_CASES: usize = 106;
/// Cases in the `hypot` group.
const HYPOT_CASES: usize = 867;
/// Cases in each of the `sin` and `cos` groups.
const ANGLE_CASES: usize = 532;
/// Cases in the `hypot3` group.
const HYPOT3_CASES: usize = 1241;
/// Cases in the `atan2` group.
const ATAN2_CASES: usize = 633;
/// Cases in the `pow` group.
const POW_CASES: usize = 582;
/// Cases in the `exp` group.
const EXP_CASES: usize = 268;
/// Cases in the `acos` group.
const ACOS_CASES: usize = 523;
/// Cases in the `element` group.
const ELEMENT_CASES: usize = 15;
/// Cases in the `toString` group.
const TEXT_CASES: usize = 853;
/// Cases in the `toFixed` group.
const TO_FIXED_CASES: usize = 734;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("js-number").group_names(),
    [
      "acos", "atan2", "cos", "element", "exp", "hypot", "hypot3", "imul", "max", "min", "pow",
      "round", "sign", "sin", "tan", "toFixed", "toInt32", "toString", "toUint32"
    ]
  );
}

#[test]
fn to_int32_wraps_as_bitwise_or_zero_does() {
  Fixture::tracked("js-number").check("toInt32", CONVERSION_CASES, |args| {
    to_int32(args[0].number()).into()
  });
}

#[test]
fn to_uint32_wraps_as_unsigned_shift_zero_does() {
  Fixture::tracked("js-number").check("toUint32", CONVERSION_CASES, |args| {
    to_uint32(args[0].number()).into()
  });
}

#[test]
fn imul_keeps_the_low_32_bits_as_math_imul_does() {
  Fixture::tracked("js-number").check("imul", IMUL_CASES, |args| {
    imul(to_uint32(args[0].number()), to_uint32(args[1].number()))
      .cast_signed()
      .into()
  });
}

#[test]
fn round_sends_ties_up_as_math_round_does() {
  Fixture::tracked("js-number").check("round", CONVERSION_CASES, |args| {
    round(args[0].number()).into()
  });
}

#[test]
fn sign_keeps_both_zeros_and_nan_as_math_sign_does() {
  Fixture::tracked("js-number").check("sign", CONVERSION_CASES, |args| {
    sign(args[0].number()).into()
  });
}

#[test]
fn min_keeps_nan_and_negative_zero_as_math_min_does() {
  Fixture::tracked("js-number").check("min", PAIR_CASES, |args| {
    min(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn max_keeps_nan_and_positive_zero_as_math_max_does() {
  Fixture::tracked("js-number").check("max", PAIR_CASES, |args| {
    max(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn hypot_rounds_as_math_hypot_does() {
  Fixture::tracked("js-number").check("hypot", HYPOT_CASES, |args| {
    hypot(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn sin_is_within_the_last_place_of_math_sin() {
  Fixture::tracked("js-number")
    .check_close("sin", ANGLE_CASES, |args| sin(args[0].number()).into());
}

#[test]
fn cos_is_within_the_last_place_of_math_cos() {
  Fixture::tracked("js-number")
    .check_close("cos", ANGLE_CASES, |args| cos(args[0].number()).into());
}

#[test]
fn hypot3_rounds_as_math_hypot_of_three_sides_does() {
  Fixture::tracked("js-number").check("hypot3", HYPOT3_CASES, |args| {
    hypot3(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn tan_is_within_the_last_places_of_math_tan() {
  Fixture::tracked("js-number")
    .check_close("tan", ANGLE_CASES, |args| tan(args[0].number()).into());
}

#[test]
fn atan2_is_within_the_last_place_of_math_atan2() {
  Fixture::tracked("js-number").check_close("atan2", ATAN2_CASES, |args| {
    atan2(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn pow_is_within_the_last_place_of_math_pow_and_refuses_what_it_refuses() {
  Fixture::tracked("js-number").check_close("pow", POW_CASES, |args| {
    pow(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn exp_is_within_the_last_place_of_math_exp() {
  Fixture::tracked("js-number").check_close("exp", EXP_CASES, |args| exp(args[0].number()).into());
}

#[test]
fn acos_is_within_the_last_place_of_math_acos_and_refuses_what_it_refuses() {
  Fixture::tracked("js-number")
    .check_close("acos", ACOS_CASES, |args| acos(args[0].number()).into());
}

#[test]
fn element_is_missing_wherever_a_typed_array_read_is_undefined() {
  let fixture = Fixture::tracked("js-number");
  let elements: Vec<u8> = fixture
    .extra("elements")
    .list()
    .iter()
    .map(JsValue::byte)
    .collect();

  fixture.check("element", ELEMENT_CASES, |args| {
    element(&elements, args[0].number()).into()
  });
}

#[test]
fn number_text_writes_a_number_as_a_template_string_does() {
  Fixture::tracked("js-number").check("toString", TEXT_CASES, |args| {
    number_text(args[0].number()).as_str().into()
  });
}

#[test]
fn to_fixed_writes_a_number_as_to_fixed_does() {
  Fixture::tracked("js-number").check("toFixed", TO_FIXED_CASES, |args| {
    to_fixed(args[0].number(), usize::try_from(args[1].count()).unwrap())
      .as_str()
      .into()
  });
}

#[test]
fn number_text_names_what_rust_s_own_writing_gets_wrong() {
  // What `{}` gives for these: "inf", "-inf", "-0", a thousand billion billion written
  // out, and 0.0000001.
  assert_eq!(number_text(f64::INFINITY), "Infinity");
  assert_eq!(number_text(f64::NEG_INFINITY), "-Infinity");
  assert_eq!(number_text(-0.0), "0");
  assert_eq!(number_text(1e21), "1e+21");
  assert_eq!(number_text(1e-7), "1e-7");
  assert_eq!(number_text(f64::NAN), "NaN");
  assert_eq!(number_text(3.5), "3.5");
  assert_eq!(number_text(-123_456.789), "-123456.789");
}
