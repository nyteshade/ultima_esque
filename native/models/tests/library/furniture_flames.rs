//! Tests that every flame a piece of furniture shows is a light of its own size, and
//! that what only glows carries no flame.

use models::{Detail, Lod, MarkerKind, Model, Modelled, Piece};

/// A piece at one level of detail.
fn built(piece: &Piece, lod: Lod) -> Model {
  piece.model(Detail::stock(lod))
}

#[test]
fn every_flame_is_a_light_with_its_size_and_a_glow_has_none() {
  let flames = |piece: &Piece| -> Vec<([f64; 2], [f64; 3])> {
    built(piece, Lod::Near)
      .markers
      .iter()
      .filter_map(|marker| match marker.kind {
        MarkerKind::Light { flame, .. } => Some((flame, [marker.at.x, marker.at.y, marker.at.z])),
        _ => None,
      })
      .collect()
  };
  // Each piece, how many flames it shows, and the least and most a flame may be tall:
  // a candle's 3 to 6 cm, a torch's hand and a half, a fire's 0.2 to 0.5 m.
  let burning = [
    (
      Piece::Hearth {
        width: 1.8,
        height: 2.6,
      },
      1,
      (0.4, 0.5),
    ),
    (Piece::Candle, 1, (0.03, 0.04)),
    (Piece::CandleStand, 1, (0.03, 0.07)),
    (Piece::Chandelier { chain: 1.0 }, 8, (0.03, 0.06)),
    (Piece::Sconce { lit: true }, 1, (0.15, 0.2)),
    (Piece::Brazier, 1, (0.2, 0.4)),
    (Piece::Lantern, 1, (0.3, 0.4)),
    (Piece::Forge { height: 2.6 }, 1, (0.15, 0.25)),
  ];

  for (piece, count, (least, most)) in burning {
    let lit = flames(&piece);

    assert_eq!(lit.len(), count, "{piece:?} flames");

    for ([width, height], at) in lit {
      assert!(
        width > 0.0 && width <= height * 2.0 + 0.5,
        "{piece:?} flame {width} wide"
      );
      assert!(
        (least..=most).contains(&height),
        "{piece:?} flame {height} tall"
      );
      assert!(at[1] > 0.0, "{piece:?} flame stands at {at:?}");
    }
  }

  // A hearth's fire stands on its embers in the middle of the fire bed, inside the
  // fireplace (whose back is at -0.45, its jambs' faces at +0.17), on the middle line.
  let hearth = flames(&Piece::Hearth {
    width: 1.8,
    height: 2.6,
  });

  for ([_, _], [x, y, z]) in hearth {
    assert!(x.abs() < 1e-6, "the hearth's fire is {x} m off its middle");
    assert!(
      (0.05..0.15).contains(&y),
      "the hearth's fire stands {y} m up"
    );
    assert!(
      (-0.33..0.17).contains(&z),
      "the hearth's fire is at {z} m, outside its firebox"
    );
  }

  // The altar's crystal and the mushrooms glow with no flame; the altar's two candles
  // burn.
  let glow = flames(&Piece::Mushrooms);

  assert_eq!(glow.len(), 1, "the mushrooms' glow");
  assert_eq!(glow[0].0, [0.0; 2], "the mushrooms show no flame");

  let altar = flames(&Piece::Altar);

  assert_eq!(altar.len(), 3, "the altar's crystal and candles");
  assert_eq!(altar[0].0, [0.0; 2], "the crystal");
}
