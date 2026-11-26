//! One straight stretch of a wall round a settlement.

use models::{Collider, Detail, Mesh, Model, Modelled, Paint, Shading, Surface, Vec3, block};

/// Height of a battlement's parapet above the wall's walk, in metres: waist high. Same
/// value as `PARAPET_HEIGHT` in `models/src/site/curtain_wall.rs`.
const PARAPET_HEIGHT: f64 = 0.9;

/// Height of a merlon above the parapet, in metres. Same value as `MERLON_HEIGHT` in
/// curtain_wall.rs.
const MERLON_HEIGHT: f64 = 0.9;

/// Width of a merlon and of the gap beside it, in metres. Same values as `MERLON` in
/// curtain_wall.rs.
const MERLON: (f64, f64) = (1.3, 0.8);

/// Thickness of the parapet, in metres. Same value as `PARAPET_THICKNESS` in
/// curtain_wall.rs.
const PARAPET_THICKNESS: f64 = 0.45;

/// How far the wall's stone wanders in colour from block to block, as a share. Same
/// value as `STONE_MOTTLE` in curtain_wall.rs.
const STONE_MOTTLE: f64 = 0.06;

/// One straight stretch of a wall, running along x with its middle over the origin and
/// its outside face to the south (+z). It stands on the highest ground under it and its
/// footing goes down past the lowest, so a wall built of stretches steps down a slope as
/// a real one does. All measures are metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallStretch {
  /// Its length along x.
  pub length: f64,
  /// Height of the wall to its walk.
  pub height: f64,
  /// Its thickness.
  pub thickness: f64,
  /// How far its footing goes below its origin.
  pub footing: f64,
  /// True for a parapet with merlons along the outside of the top.
  pub toothed: bool,
  /// Colour of the stone, as three sRGB bytes.
  pub stone: [u8; 3],
}

impl Modelled for WallStretch {
  fn model(&self, detail: Detail) -> Model {
    let stone = Paint::new(self.stone, Surface::Masonry).mottled(STONE_MOTTLE);
    let mut solid = Mesh::new();
    let body = block(self.length, self.height + self.footing, self.thickness);

    solid.add(&body.moved(Vec3::Y * -self.footing), &stone, Shading::Flat);

    if self.toothed {
      let parapet = PARAPET_THICKNESS.min(self.thickness);
      let outside = Vec3::Z * ((self.thickness - parapet) / 2.0);

      solid.add(
        &block(self.length, PARAPET_HEIGHT, parapet).moved(outside + Vec3::Y * self.height),
        &stone,
        Shading::Flat,
      );

      if detail.shows(MERLON.1) {
        let count = (self.length / (MERLON.0 + MERLON.1)).round().max(1.0);
        let pitch = self.length / count;
        let width = pitch * MERLON.0 / (MERLON.0 + MERLON.1);
        let mut at = 0.0;

        while at < count {
          let x = -self.length / 2.0 + (at + 0.5) * pitch;

          solid.add(
            &block(width, MERLON_HEIGHT, parapet)
              .moved(outside + Vec3::new(x, self.height + PARAPET_HEIGHT, 0.0)),
            &stone,
            Shading::Flat,
          );
          at += 1.0;
        }
      }
    }

    Model {
      solid,
      colliders: vec![Collider::rect(
        0.0,
        0.0,
        self.length / 2.0,
        self.thickness / 2.0,
        self.height,
      )],
      ..Model::new()
    }
  }
}
