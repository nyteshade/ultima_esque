//! One entry of the manifest's `terrains` list.

use super::WaterSurface;
use super::hex_color::hex_rgb;
use crate::world_error::WorldError;
use serde::{Deserialize, Serialize};

/// One kind of terrain, such as grass or deep water.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terrain {
  /// The terrain's name in the catalog, such as `forest`.
  pub id: String,
  /// The ground material to draw it with, such as `forest_floor`.
  pub material: String,
  /// Ground colour as `#rrggbb`.
  pub color: String,
  /// The water that lies over this terrain, for the terrains that are under water.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub water: Option<WaterSurface>,
}

impl Terrain {
  /// The ground colour as three sRGB bytes: red, green and blue, each 0–255.
  ///
  /// # Errors
  ///
  /// [`WorldError::BadColor`] when `color` is not a hash and six hex digits.
  pub fn color_rgb(&self) -> Result<[u8; 3], WorldError> {
    hex_rgb(&self.color).ok_or_else(|| WorldError::BadColor {
      terrain: self.id.clone(),
      color: self.color.clone(),
    })
  }

  /// The colour of the water that lies over this terrain, as three sRGB bytes, or `None`
  /// for a terrain with no water over it.
  ///
  /// # Errors
  ///
  /// [`WorldError::BadColor`] when the water's `color` is not a hash and six hex digits.
  pub fn water_rgb(&self) -> Result<Option<[u8; 3]>, WorldError> {
    self
      .water
      .as_ref()
      .map(|water| {
        hex_rgb(&water.color).ok_or_else(|| WorldError::BadColor {
          terrain: self.id.clone(),
          color: water.color.clone(),
        })
      })
      .transpose()
  }
}
