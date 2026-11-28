//! What a person looks like, as the renderer is told it: seven dyes and the pieces worn.

use models::{HairStyle, LifePiece, eye_colour_of, hair_colour_of, skin_tone_of};
use rules::color::srgb_to_linear;
use rules::interiors::furnishing::Palette;
use rules::{FigureLook, Hat};

/// The skin tone, hair colour and eye colour of the person whose number is `number`, as
/// linear light: the person's own, unless their look names a colour.
fn complexion(number: u64) -> ([f64; 3], [f64; 3], [f64; 3]) {
  (
    skin_tone_of(number).linear,
    hair_colour_of(number).linear,
    eye_colour_of(number).linear,
  )
}

/// The tunic, hose and cloak a figure has when its look gives none: the traveller's.
const TUNIC: [u8; 3] = [0x3f, 0x6b, 0x8a];
/// See [`TUNIC`].
const HOSE: [u8; 3] = [0x5a, 0x4a, 0x3a];
/// See [`TUNIC`].
const CLOAK: [u8; 3] = [0x6a, 0x2f, 0x3f];
/// An apron's undyed linen.
const LINEN: [u8; 3] = [0xd8, 0xd0, 0xbc];

/// One in this many of the men a look leaves bareheaded or capped grows a beard, by
/// their own number.
const BEARDED_ONE_IN: u64 = 3;

/// What a person looks like to the renderer: a colour for each dye slot of
/// `models::Dye::SLOTS` (linear, with what glows on the accent), the pieces worn, the
/// build, and which of the person's models they are drawn from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
  /// Skin, hair, tunic, hose, cloak and accent, each linear red, green, blue and glow.
  pub dyes: [[f64; 4]; 7],
  /// The pieces worn, as `LifePiece::mask`.
  pub pieces: u32,
  /// Which of the person's models this is: the hair style's number, `HairStyle::number`.
  /// The model carries that style's hair alone, so the hair is not a piece.
  pub variant: u8,
  /// How stout: 1 is the ordinary build.
  pub girth: f64,
  /// How tall: 1 is the ordinary height.
  pub height: f64,
}

/// A colour as a dye: linear, glowing not at all.
fn dye(srgb: [u8; 3]) -> [f64; 4] {
  let [red, green, blue] = srgb_to_linear(srgb);

  [red, green, blue, 0.0]
}

/// The hair a person shows, unless a hood is drawn up over the head. A hood is a cloth
/// shell over the whole skull, so nothing of the hair shows under it; a straw hat, a cap
/// and a helm all leave the hair below them showing, so those keep the style.
fn hair_style(hat: Option<Hat>, number: u64, woman: bool) -> Option<HairStyle> {
  if hat == Some(Hat::Hood) {
    return None;
  }

  Some(HairStyle::of(number, woman))
}

/// The piece of the hair a person shows, or none when a hood covers it. The piece does not
/// pick the style: the person's model does, by its variant. The piece only says whether
/// the hair the model carries is drawn at all, which a hood or a helm needs because hair
/// falls below both.
fn hair_piece(hat: Option<Hat>, number: u64, woman: bool) -> Option<LifePiece> {
  hair_style(hat, number, woman).map(HairStyle::piece)
}

/// Which of the person's models the look is drawn from: the hair style's number, or the
/// crop's when a hood is drawn up and no hair shows. A hood's model is the crop's, so a
/// hooded crowd draws from one model rather than six.
fn hair_variant(hat: Option<Hat>, number: u64, woman: bool) -> u8 {
  hair_style(hat, number, woman)
    .unwrap_or(HairStyle::Crop)
    .number()
}

/// The piece a hat is.
fn hat_piece(hat: Hat) -> LifePiece {
  match hat {
    Hat::Straw => LifePiece::StrawHat,
    Hat::Cap => LifePiece::Cap,
    Hat::Hood => LifePiece::Hood,
  }
}

/// The colour `#rrggbb` stands for, or `None` for text that is not one.
#[must_use]
pub fn hex_color(text: &str) -> Option<[u8; 3]> {
  let digits = text.strip_prefix('#')?;

  if digits.len() != 6 {
    return None;
  }

  let byte = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();

  Some([byte(0)?, byte(2)?, byte(4)?])
}

impl Look {
  /// The look of someone the outdoor rules dress (`FigureLook`), who wears a cloak or not
  /// as `cloak` says, `number` telling them from the next.
  #[must_use]
  pub fn of_figure(look: &FigureLook, cloak: bool, number: u64) -> Self {
    let mut pieces = vec![hat_piece(look.hat)];

    if cloak || look.hat == Hat::Hood {
      pieces.push(LifePiece::Cloak);
    }

    if look.skirt {
      pieces.push(LifePiece::Skirt);
    } else if look.hat != Hat::Hood && number.is_multiple_of(BEARDED_ONE_IN) {
      pieces.push(LifePiece::Beard);
    }

    pieces.extend(hair_piece(Some(look.hat), number, look.skirt));

    let (skin, hair, eyes) = complexion(number);

    Self {
      dyes: [
        [skin[0], skin[1], skin[2], 0.0],
        look.hair.map_or([hair[0], hair[1], hair[2], 0.0], dye),
        dye(look.tunic),
        dye(look.hose),
        dye(look.cloak),
        dye(LINEN),
        [eyes[0], eyes[1], eyes[2], 0.0],
      ],
      pieces: LifePiece::mask(&pieces),
      variant: hair_variant(Some(look.hat), number, look.skirt),
      girth: look.girth.unwrap_or(1.0),
      height: look.height.unwrap_or(1.0),
    }
  }

  /// The look of someone of a settlement (`Palette`, as a plan or the townsfolk rule
  /// gives it), who wears a cloak or not as `cloak` says.
  #[must_use]
  pub fn of_palette(palette: &Palette, cloak: bool, number: u64) -> Self {
    let color = |text: Option<&str>, fallback| text.and_then(hex_color).unwrap_or(fallback);
    let hat = match palette.hat {
      Some("hood") => Some(Hat::Hood),
      Some("straw") => Some(Hat::Straw),
      Some("cap") => Some(Hat::Cap),
      _ => None,
    };
    let skirt = palette.skirt.unwrap_or(false);
    let mut pieces: Vec<LifePiece> = hat.map(hat_piece).into_iter().collect();

    if cloak || hat == Some(Hat::Hood) {
      pieces.push(LifePiece::Cloak);
    }

    if skirt {
      pieces.push(LifePiece::Skirt);
    } else if hat != Some(Hat::Hood) && number.is_multiple_of(BEARDED_ONE_IN) {
      pieces.push(LifePiece::Beard);
    }

    pieces.extend(hair_piece(hat, number, skirt));

    let (skin, hair, eyes) = complexion(number);
    let named = |text: Option<&str>, fallback: [f64; 3]| {
      text.and_then(hex_color).map_or(fallback, srgb_to_linear)
    };

    Self {
      dyes: [
        {
          let [red, green, blue] = named(palette.skin, skin);

          [red, green, blue, 0.0]
        },
        {
          let [red, green, blue] = named(palette.hair, hair);

          [red, green, blue, 0.0]
        },
        dye(color(palette.tunic, TUNIC)),
        dye(color(palette.hose, HOSE)),
        dye(color(palette.cloak, CLOAK)),
        dye(LINEN),
        [eyes[0], eyes[1], eyes[2], 0.0],
      ],
      pieces: LifePiece::mask(&pieces),
      variant: hair_variant(hat, number, skirt),
      girth: palette.girth.unwrap_or(1.0),
      height: palette.height.unwrap_or(1.0),
    }
  }

  /// The same look with `pieces` worn as well.
  #[must_use]
  pub fn with(self, pieces: &[LifePiece]) -> Self {
    Self {
      pieces: self.pieces | LifePiece::mask(pieces),
      ..self
    }
  }

  /// The same look with `pieces` taken off. Taking off every hair piece leaves no hair
  /// showing, so the look is drawn from the crop's model, which carries the least hair.
  #[must_use]
  pub fn without(self, pieces: &[LifePiece]) -> Self {
    let pieces = self.pieces & !LifePiece::mask(pieces);
    let bare = LifePiece::HAIR
      .iter()
      .all(|piece| pieces & piece.bit() == 0);

    Self {
      pieces,
      variant: if bare {
        HairStyle::Crop.number()
      } else {
        self.variant
      },
      ..self
    }
  }

  /// The same look with the accent (an apron, a lantern's glass) in `srgb`, glowing by
  /// `glow`.
  #[must_use]
  pub fn accent(self, srgb: [u8; 3], glow: f64) -> Self {
    let mut dyes = self.dyes;
    let [red, green, blue] = srgb_to_linear(srgb);

    dyes[5] = [red, green, blue, glow];

    Self { dyes, ..self }
  }

  /// How the figure is stretched: its girth across and front to back, its height up.
  #[must_use]
  pub fn size(&self) -> [f64; 3] {
    [
      self.girth * self.height,
      self.height,
      self.girth * self.height,
    ]
  }
}
