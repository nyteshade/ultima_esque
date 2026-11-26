//! What someone looks like and wears.

/// What a person in a plan looks like and wears, as far as the plan says: whatever it
/// leaves out is as the figure is made by default. Mirrors the palette `person` in
/// `renderer/interiors/furniture/person.js` hands to `createCharacter`. Colours are
/// `#rrggbb`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Palette {
  /// Colour of the tunic.
  pub tunic: Option<&'static str>,
  /// Colour of the hose.
  pub hose: Option<&'static str>,
  /// Colour of the cloak.
  pub cloak: Option<&'static str>,
  /// Colour of the hair.
  pub hair: Option<&'static str>,
  /// Colour of the skin.
  pub skin: Option<&'static str>,
  /// What is worn on the head: `hood`, `straw` or `cap`.
  pub hat: Option<&'static str>,
  /// True for someone in a skirt.
  pub skirt: Option<bool>,
  /// How stout they are: 1 is the usual build.
  pub girth: Option<f64>,
  /// How tall they are: 1 is the usual height.
  pub height: Option<f64>,
}
