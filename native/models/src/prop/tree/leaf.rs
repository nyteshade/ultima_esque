//! One leaf, needle spray or leaflet as a small folded sheet.

use rules::color::Rgb;

use crate::math::Vec3;
use crate::mesh::{Mesh, Surface, Vertex};
use crate::number::{index, narrow};

/// How far along a leaf its widest point is, as a share of its length: just short of
/// the middle, as a beech or an oak leaf's is.
const WIDEST_AT: f64 = 0.45;

/// One leaf to add to a mesh of sheets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Leaf {
  /// Where its stalk joins the twig.
  pub(super) base: Vec3,
  /// The way it points, one metre long.
  pub(super) along: Vec3,
  /// The side its upper face looks to, one metre long and square to `along`.
  pub(super) face: Vec3,
  /// Its length, in metres.
  pub(super) length: f64,
  /// Its width at the widest, in metres.
  pub(super) width: f64,
  /// How far its two halves are folded up from flat along the midrib, as a share of its
  /// width: 0 is flat, 0.3 a shallow V.
  pub(super) fold: f64,
  /// The normal it is lit by, one metre long: leaning out from the crown, so the crown
  /// lights as one rounded mass.
  pub(super) normal: Vec3,
  /// Its colour in linear light.
  pub(super) color: Rgb,
  /// How far the wind moves it, 0–1.
  pub(super) wind: f64,
}

impl Leaf {
  /// Adds the leaf to `mesh` as two triangles that meet along its midrib: stalk, one
  /// edge, tip, the other edge.
  pub(super) fn add_to(&self, mesh: &mut Mesh) {
    let aside = self.along.cross(self.face) * (self.width / 2.0);
    let middle =
      self.base + self.along * (self.length * WIDEST_AT) + self.face * (self.width * self.fold);
    let corners = [
      self.base,
      middle + aside,
      self.base + self.along * self.length,
      middle - aside,
    ];
    let first = index(mesh.vertices.len());

    mesh.vertices.extend(corners.map(|corner| Vertex {
      position: [narrow(corner.x), narrow(corner.y), narrow(corner.z)],
      normal: [
        narrow(self.normal.x),
        narrow(self.normal.y),
        narrow(self.normal.z),
      ],
      color: self.color.map(narrow),
      surface: Surface::Leaf,
      wind: narrow(self.wind),
    }));
    mesh
      .indices
      .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
  }
}
