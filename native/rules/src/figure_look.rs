//! What one of the world's people wears, as the rules that place them say it: the one
//! look of a farmhand, a miller, a keeper, an angler and a traveller on the road.

/// What a figure wears on its head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hat {
  /// A wide straw hat, for work in the sun. `'straw'` in the JavaScript.
  Straw,
  /// A close cap. `'cap'` in the JavaScript.
  Cap,
  /// A hood, drawn up against the weather. `'hood'` in the JavaScript.
  Hood,
}

impl Hat {
  /// The hat's name as `createCharacter` in character.js takes it.
  #[must_use]
  pub fn id(self) -> &'static str {
    match self {
      Self::Straw => "straw",
      Self::Cap => "cap",
      Self::Hood => "hood",
    }
  }
}

/// The palette and build of one figure: what `createCharacter` in
/// `renderer/character/character.js` is given, and `Look` in road-walkers.js. Colours are
/// sRGB bytes, as the `#rrggbb` text of the JavaScript; whatever is `None` is left as the
/// figure's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FigureLook {
  /// Colour of the tunic or smock.
  pub tunic: [u8; 3],
  /// Colour of the hose.
  pub hose: [u8; 3],
  /// Colour of the cloak.
  pub cloak: [u8; 3],
  /// What is worn on the head.
  pub hat: Hat,
  /// Colour of the hair, if not the figure's own.
  pub hair: Option<[u8; 3]>,
  /// True for a figure in a skirt.
  pub skirt: bool,
  /// How stout the figure is, as a multiple of the ordinary build; `None` for ordinary.
  pub girth: Option<f64>,
  /// How tall the figure is, as a multiple of the ordinary height; `None` for ordinary.
  pub height: Option<f64>,
}
