//! The timber deck every bridge shares.

use models::{Collider, Detail, Mesh, Model, Modelled, Paint, Shading, Surface, Vec3, block};

/// How long the deck is, in tiles: it spans its own tile and reaches 0.7 of a tile onto
/// each bank. Same value as the `2.4` of `buildBridgeDeck` in
/// `renderer/chunk-fixtures.js`.
const LENGTH_TILES: f64 = 2.4;

/// Width and thickness of the planked deck, in metres. Same values as in
/// `buildBridgeDeck`.
const DECK: (f64, f64) = (3.8, 0.35);

/// A rail: its thickness along the bridge's width and its height, where its middle is
/// above the deck and how far from the middle line, in metres. Same values as in
/// `buildBridgeDeck`.
const RAIL: (f64, f64, f64, f64) = (0.2, 0.15, 1.0, 1.8);

/// A pile: its side and its length, how far its middle is below the deck's top and how
/// far from the middle line, in metres, and how far along the deck the two pairs stand
/// from its middle, in tiles. Same values as in `buildBridgeDeck`.
const PILE: (f64, f64, f64, f64, f64) = (0.4, 4.0, 1.6, 1.7, 0.45);

/// How far apart the posts that carry the rails stand, in metres: a 2 m bay, the length
/// a 15 cm rail spans without sagging. The browser version's rails had no posts but the
/// four piles.
const RAIL_BAY: f64 = 2.0;

/// Side of a rail post, in metres: a 12 cm post under a 15 cm rail.
const RAIL_POST: f64 = 0.12;

/// Colours of the planks, the rails and the piles. Same values as in `buildBridgeDeck`:
/// `#8a6a45`, `#6f5436` and `#5d4630`.
const COLORS: ([u8; 3], [u8; 3], [u8; 3]) =
  ([0x8a, 0x6a, 0x45], [0x6f, 0x54, 0x36], [0x5d, 0x46, 0x30]);

/// A bridge's deck: planks, two rails on posts and four piles, running along x with the
/// top of the planks at y = 0 and its middle over the origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BridgeDeck {
  /// Side of a map tile, in metres.
  pub tile: f64,
}

impl Modelled for BridgeDeck {
  fn model(&self, detail: Detail) -> Model {
    let length = self.tile * LENGTH_TILES;
    let wood = |color: [u8; 3]| Paint::new(color, Surface::Wood);
    let mut solid = Mesh::new();
    let mut colliders = Vec::new();

    solid.add(
      &block(length, DECK.1, DECK.0).moved(Vec3::Y * -DECK.1),
      &wood(COLORS.0),
      Shading::Flat,
    );

    for side in [-1.0, 1.0] {
      let (thick, tall, up, out) = RAIL;

      solid.add(
        &block(length, tall, thick).moved(Vec3::new(0.0, up - tall / 2.0, side * out)),
        &wood(COLORS.1),
        Shading::Flat,
      );
      colliders.push(Collider::rect(
        0.0,
        side * out,
        length / 2.0,
        thick / 2.0,
        up,
      ));

      if detail.shows(RAIL_POST) {
        let bays = (length / RAIL_BAY).round().max(1.0);
        let mut post = 0.0;

        while post <= bays {
          let x = -length / 2.0 + RAIL_POST / 2.0 + (length - RAIL_POST) * post / bays;

          solid.add(
            &block(RAIL_POST, up, RAIL_POST).moved(Vec3::new(x, 0.0, side * out)),
            &wood(COLORS.1),
            Shading::Flat,
          );
          post += 1.0;
        }
      }

      for end in [-1.0, 1.0] {
        let (thick, long, below, out, along) = PILE;

        solid.add(
          &block(thick, long, thick).moved(Vec3::new(
            end * self.tile * along,
            -below - long / 2.0,
            side * out,
          )),
          &wood(COLORS.2),
          Shading::Flat,
        );
      }
    }

    Model {
      solid,
      colliders,
      ..Model::new()
    }
  }
}
