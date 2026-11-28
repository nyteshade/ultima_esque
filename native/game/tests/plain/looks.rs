//! What a person's look says they wear: exactly one hair style, unless a hood covers the
//! head.

use game::Look;
use models::{HairStyle, LifePiece};
use rules::FigureLook;
use rules::Hat;
use rules::interiors::furnishing::Palette;

/// How many people a look is made for: enough that every style of both sexes comes up.
const PEOPLE: u64 = 200;

/// The pieces of `look` that are hair styles.
fn hair_of(look: &Look) -> Vec<LifePiece> {
  LifePiece::HAIR
    .into_iter()
    .filter(|piece| look.pieces & piece.bit() != 0)
    .collect()
}

/// A figure's look, bareheaded or in each hat, in a skirt or not.
fn figure(hat: Hat, skirt: bool, number: u64) -> Look {
  Look::of_figure(
    &FigureLook {
      tunic: [0x3f, 0x6b, 0x8a],
      hose: [0x5a, 0x4a, 0x3a],
      cloak: [0x6a, 0x2f, 0x3f],
      hat,
      hair: None,
      skirt,
      girth: None,
      height: None,
    },
    false,
    number,
  )
}

/// A settlement person's look, bareheaded or in each hat, in a skirt or not.
fn palette(hat: Option<&'static str>, skirt: bool, number: u64) -> Look {
  Look::of_palette(
    &Palette {
      tunic: None,
      hose: None,
      hair: None,
      skin: None,
      cloak: None,
      hat,
      skirt: Some(skirt),
      girth: None,
      height: None,
    },
    false,
    number,
  )
}

#[test]
fn every_person_shows_exactly_one_hair_style() {
  for number in 0..PEOPLE {
    for skirt in [false, true] {
      for hat in [Hat::Straw, Hat::Cap] {
        let look = figure(hat, skirt, number);
        let hair = hair_of(&look);

        assert_eq!(
          hair.len(),
          1,
          "{number} in a {hat:?}, skirt {skirt}: {hair:?}"
        );
        assert_eq!(
          hair[0],
          HairStyle::of(number, skirt).piece(),
          "{number} in a {hat:?}, skirt {skirt}: the wrong style"
        );
      }
    }
  }
}

#[test]
fn a_settlement_person_shows_exactly_one_hair_style() {
  for number in 0..PEOPLE {
    for skirt in [false, true] {
      for hat in [None, Some("straw"), Some("cap")] {
        let look = palette(hat, skirt, number);
        let hair = hair_of(&look);

        assert_eq!(
          hair.len(),
          1,
          "{number} in a {hat:?}, skirt {skirt}: {hair:?}"
        );
        assert_eq!(
          hair[0],
          HairStyle::of(number, skirt).piece(),
          "{number} in a {hat:?}, skirt {skirt}: the wrong style"
        );
      }
    }
  }
}

#[test]
fn a_hood_covers_the_hair() {
  for number in 0..PEOPLE {
    for skirt in [false, true] {
      let look = figure(Hat::Hood, skirt, number);

      assert!(
        hair_of(&look).is_empty(),
        "{number} in a hood, skirt {skirt}: {:?}",
        hair_of(&look)
      );
      assert!(
        look.pieces & LifePiece::Hood.bit() != 0,
        "{number}: a hood with no hood"
      );
    }
  }
}
