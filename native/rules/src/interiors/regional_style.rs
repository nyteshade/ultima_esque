//! How settlements are built in each climate. Mirrors `REGIONAL` in
//! `renderer/interiors/climate.js`.

use super::climate::Climate;

/// How a settlement is built in one climate. Mirrors the `RegionalStyle` typedef in
/// climate.js. Colours are `#rrggbb`, as the JavaScript holds them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionalStyle {
  /// Wall colours houses are built in.
  pub walls: [&'static str; 3],
  /// Roof colours.
  pub roofs: [&'static str; 3],
  /// True where houses are built of planks instead of stone.
  pub timber: bool,
  /// True where roofs are nearly flat.
  pub flat: bool,
  /// Colour of the open ground.
  pub ground: &'static str,
  /// True where no grass grows between the houses.
  pub bare: bool,
  /// True where trees grow in the streets.
  pub trees: bool,
}

/// Sun-baked mud brick under flat roofs on bare sand. Same values as `REGIONAL.arid`.
const ARID: RegionalStyle = RegionalStyle {
  walls: ["#dcc592", "#d2b983", "#e4d0a2"],
  roofs: ["#c9ae7a", "#bfa26e", "#d4bb8a"],
  timber: false,
  flat: true,
  ground: "#d2ba78",
  bare: true,
  trees: false,
};

/// Dark timber under dark roofs among trees. Same values as `REGIONAL.boreal`.
const BOREAL: RegionalStyle = RegionalStyle {
  walls: ["#7a5c3e", "#6e5238", "#86684a"],
  roofs: ["#4a4038", "#55493c", "#3f3a34"],
  timber: true,
  flat: false,
  ground: "#6f8a52",
  bare: false,
  trees: true,
};

/// Timber under snow-covered roofs on snow. Same values as `REGIONAL.cold`.
const COLD: RegionalStyle = RegionalStyle {
  walls: ["#8a6a48", "#7a5c3e", "#96764f"],
  roofs: ["#e9eef0", "#dfe6e9", "#f2f5f6"],
  timber: true,
  flat: false,
  ground: "#dde4e6",
  bare: true,
  trees: true,
};

/// Pale timber under thatch on lush grass. Same values as `REGIONAL.tropic`.
const TROPIC: RegionalStyle = RegionalStyle {
  walls: ["#9a7a4e", "#8a6c44", "#a88856"],
  roofs: ["#b89a52", "#a88a48", "#c2a45c"],
  timber: true,
  flat: false,
  ground: "#5f9440",
  bare: false,
  trees: true,
};

/// How settlements are built in a climate. `None` for temperate country, because there
/// a settlement picks a style of its own.
pub fn regional_style(climate: Climate) -> Option<&'static RegionalStyle> {
  match climate {
    Climate::Temperate => None,
    Climate::Arid => Some(&ARID),
    Climate::Boreal => Some(&BOREAL),
    Climate::Cold => Some(&COLD),
    Climate::Tropic => Some(&TROPIC),
  }
}
