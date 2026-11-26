//! One finished model.

use crate::math::{Frame, Vec3};
use crate::mesh::{Bounds, Mesh};

use super::collider::Collider;
use super::marker::Marker;
use super::moving_part::MovingPart;

/// A model at one level of detail: what to draw, and what the game needs to know.
///
/// `solid` is closed, faces out and can be drawn with back faces culled. `sheets` are
/// thin things with two faces and no inside (leaves, cloth, a rug): draw them without
/// culling. Both are in metres, standing on y = 0 with the model's middle over the
/// origin and its front to the south (+z).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Model {
  /// Everything with an inside: closed and facing out.
  pub solid: Mesh,
  /// Everything thin enough to be seen from both sides.
  pub sheets: Mesh,
  /// Parts that turn: doors, sails. Each a closed solid of its own.
  pub moving: Vec<MovingPart>,
  /// Where the model is solid to someone walking.
  pub colliders: Vec<Collider>,
  /// Lights, smoke and ways in.
  pub markers: Vec<Marker>,
}

impl Model {
  /// A model with nothing in it.
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  /// How many triangles the model has in all, moving parts included.
  #[must_use]
  pub fn triangle_count(&self) -> usize {
    self.solid.triangle_count()
      + self.sheets.triangle_count()
      + self
        .moving
        .iter()
        .map(|part| part.mesh.triangle_count() + part.sheets.triangle_count())
        .sum::<usize>()
  }

  /// The box everything drawn fits in, or `None` for an empty model.
  #[must_use]
  pub fn bounds(&self) -> Option<Bounds> {
    [&self.solid, &self.sheets]
      .into_iter()
      .chain(
        self
          .moving
          .iter()
          .flat_map(|part| [&part.mesh, &part.sheets]),
      )
      .filter_map(Mesh::bounds)
      .reduce(|all, next| all.joined(&next))
  }

  /// Adds everything in `other`, turned by `turn` radians about the vertical and then
  /// moved by `by` metres: how a piece of furniture is stood in a room and a house in a
  /// street.
  pub fn add_placed(&mut self, other: &Self, turn: f64, by: Vec3) {
    let frame = Frame::IDENTITY.turned_y(turn).moved(by);

    self.solid.append_placed(&other.solid, &frame);
    self.sheets.append_placed(&other.sheets, &frame);
    self.moving.extend(other.moving.iter().map(|part| {
      let (mut mesh, mut sheets) = (Mesh::new(), Mesh::new());

      mesh.append_placed(&part.mesh, &frame);
      sheets.append_placed(&part.sheets, &frame);

      MovingPart {
        mesh,
        sheets,
        pivot: frame.point(part.pivot),
        axis: frame.direction(part.axis),
        motion: part.motion,
      }
    }));
    self.colliders.extend(
      other
        .colliders
        .iter()
        .map(|collider| collider.placed(turn, by)),
    );
    self
      .markers
      .extend(other.markers.iter().map(|marker| Marker {
        at: frame.point(marker.at),
        facing: marker.facing + turn,
        ..*marker
      }));
  }

  /// Adds everything in `other` where it is.
  pub fn add(&mut self, other: &Self) {
    self.add_placed(other, 0.0, Vec3::ZERO);
  }
}
