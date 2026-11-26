//! One thing standing on the land.

use std::sync::Arc;

use models::{LodChain, Vec3};
use render::{ModelId, PlacedThing, narrow};

use super::model_book::ModelBook;
use super::quaternion::{about, after};
use super::subject::Subject;

/// One thing standing on the land: what it is, where, and how it is turned. Places are
/// metres east of the map's west edge and south of its north edge; a thing of a
/// settlement that straddles the map's edge keeps the settlement's own side of it, so
/// its place may lie a little outside the map.
#[derive(Debug, Clone, PartialEq)]
pub struct Standing {
  /// What it is.
  pub subject: Subject,
  /// Metres east.
  pub x: f64,
  /// Height of its origin above mean sea level, in metres.
  pub y: f64,
  /// Metres south.
  pub z: f64,
  /// How it is turned about the vertical, in radians: a quarter turn carries a front
  /// that faces south to face east.
  pub turn: f64,
  /// How it leans to lie along sloping ground: metres its own +x end and its own +z end
  /// rise per metre. Nothing that stands upright leans.
  pub lean: (f64, f64),
  /// What its colour is multiplied by.
  pub tint: [f64; 3],
}

impl Standing {
  /// A thing standing upright, in its own colours.
  #[must_use]
  pub fn upright(subject: Subject, x: f64, y: f64, z: f64, turn: f64) -> Self {
    Self {
      subject,
      x,
      y,
      z,
      turn,
      lean: (0.0, 0.0),
      tint: [1.0; 3],
    }
  }

  /// How the thing is turned, as a unit quaternion (x, y, z, w): about the vertical by
  /// `turn`, then tipped by the shortest way so that its own upright is square to ground
  /// that climbs as `lean` says.
  #[must_use]
  pub fn turned(&self) -> [f32; 4] {
    let about_vertical = about(Vec3::Y, self.turn);
    // The ground's own upright: it climbs `lean.0` toward the thing's +x and `lean.1`
    // toward its +z, so its surface faces the other way by as much.
    let along =
      Vec3::X.turned_y(self.turn) * self.lean.0 + Vec3::Z.turned_y(self.turn) * self.lean.1;
    let upright = (Vec3::Y - along).unit_or(Vec3::Y);
    // The shortest turn carrying straight up onto that: about their cross product, by
    // the angle between them.
    let axis = Vec3::Y.cross(upright);
    let cosine = 1.0 + Vec3::Y.dot(upright);
    let length = (axis.dot(axis) + cosine * cosine).sqrt();
    let tipped = if length > 0.0 {
      [
        axis.x / length,
        axis.y / length,
        axis.z / length,
        cosine / length,
      ]
    } else {
      [0.0, 0.0, 0.0, 1.0]
    };

    after(tipped, about_vertical).map(narrow)
  }

  /// The thing as the renderer draws it in the chunk whose north-west corner is
  /// `corner`, in metres, with the number and the model it is drawn from. `None` for a
  /// prop of a species there is no model of.
  #[must_use]
  pub fn placed(
    &self,
    book: &ModelBook,
    corner: (f64, f64),
  ) -> Option<(PlacedThing, ModelId, Arc<LodChain>)> {
    let (model, chain) = self.subject.chain(book)?;

    Some((
      PlacedThing {
        model,
        place: [
          narrow(self.x - corner.0),
          narrow(self.y),
          narrow(self.z - corner.1),
        ],
        turn: self.turned(),
        scale: 1.0,
        tint: self.tint.map(narrow),
        leaf_tint: self.tint.map(narrow),
        // Each tree of a settlement is as far into the wind's sway as it is turned.
        phase: narrow(self.turn),
        casts_shadow: !self.subject.lies_flat(),
      },
      model,
      chain,
    ))
  }
}
