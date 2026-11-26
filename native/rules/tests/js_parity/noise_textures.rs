//! `rules::textures` against the painters of `renderer/textures/noise-textures.js`.

use std::fmt::Write;

use fixture_support::{Fixture, JsValue};
use rules::textures::{
  CLOUD_SHADE_TEXELS, GROUND_DETAIL_TEXELS, WATER_NORMAL_TEXELS, cloud_shade_pixel,
  ground_detail_pixel, painted, water_normal_pixel,
};

/// A texture's side as a count of things in memory.
fn side(texels: u32) -> usize {
  usize::try_from(texels).unwrap()
}

/// Requires every row of a painted texture to be the row the JavaScript painted, written
/// as the fixture writes it: two hexadecimal digits per byte.
fn same_rows(painted: &[u8], bytes_per_row: usize, rows: &JsValue, texels: u32) {
  let rows = rows.list();

  assert_eq!(rows.len(), side(texels), "rows in the fixture");
  assert_eq!(
    painted.len(),
    bytes_per_row * rows.len(),
    "bytes in the painted texture"
  );

  for (number, (ours, theirs)) in painted.chunks(bytes_per_row).zip(rows).enumerate() {
    let ours = ours.iter().fold(String::new(), |mut text, byte| {
      let _ = write!(text, "{byte:02x}");

      text
    });

    assert_eq!(ours, theirs.text(), "row {number}");
  }
}

#[test]
fn the_fixture_holds_no_groups_only_the_three_textures() {
  let fixture = Fixture::tracked("noise-textures");
  let sizes = fixture.extra("sizes");

  assert!(fixture.group_names().is_empty());
  assert_eq!(
    sizes.field("CLOUD_SHADE_TEXELS").count(),
    CLOUD_SHADE_TEXELS
  );
  assert_eq!(
    sizes.field("GROUND_DETAIL_TEXELS").count(),
    GROUND_DETAIL_TEXELS
  );
  assert_eq!(
    sizes.field("WATER_NORMAL_TEXELS").count(),
    WATER_NORMAL_TEXELS
  );
}

#[test]
fn every_texel_of_the_waters_normal_map_is_the_one_javascript_paints() {
  same_rows(
    &painted(WATER_NORMAL_TEXELS, water_normal_pixel),
    3 * side(WATER_NORMAL_TEXELS),
    &Fixture::tracked("noise-textures").extra("waterNormal"),
    WATER_NORMAL_TEXELS,
  );
}

#[test]
fn every_texel_of_the_grounds_grain_is_the_one_javascript_paints() {
  same_rows(
    &painted(GROUND_DETAIL_TEXELS, |u, v| [ground_detail_pixel(u, v)]),
    side(GROUND_DETAIL_TEXELS),
    &Fixture::tracked("noise-textures").extra("groundDetail"),
    GROUND_DETAIL_TEXELS,
  );
}

#[test]
fn every_texel_of_the_floe_map_is_the_one_javascript_paints() {
  same_rows(
    &painted(CLOUD_SHADE_TEXELS, |u, v| [cloud_shade_pixel(u, v)]),
    side(CLOUD_SHADE_TEXELS),
    &Fixture::tracked("noise-textures").extra("cloudShade"),
    CLOUD_SHADE_TEXELS,
  );
}
