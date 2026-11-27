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
    self.add_lit(mesh, [1.0; 3]);
  }

  /// As [`Leaf::add_to`], with its colour brighter or darker at its stalk, across its
  /// middle and at its tip by the three factors of `lit`: a card that stands for
  /// something lit differently along its length, such as a whole bough of needles.
  pub(super) fn add_lit(&self, mesh: &mut Mesh, lit: [f64; 3]) {
    let aside = self.along.cross(self.face) * (self.width / 2.0);
    let middle =
      self.base + self.along * (self.length * WIDEST_AT) + self.face * (self.width * self.fold);
    let corners = [
      self.base,
      middle + aside,
      self.base + self.along * self.length,
      middle - aside,
    ];

    self.add_corners(mesh, corners, [lit[0], lit[1], lit[2], lit[1]]);
  }

  /// Adds a card of the leaf's colour, light and wind with the four `corners` given in
  /// order round it, each brighter or darker by its factor of `lights`: a card of
  /// another outline than a leaf's, such as a spray of needles cut to the stretch of
  /// bough it stands for. Its own `base`, `along`, `face`, `length`, `width` and
  /// `fold` are not read.
  pub(super) fn add_corners(&self, mesh: &mut Mesh, corners: [Vec3; 4], lights: [f64; 4]) {
    let first = index(mesh.vertices.len());

    mesh.vertices.extend(
      corners
        .into_iter()
        .zip(lights)
        .map(|(corner, light)| Vertex {
          position: [narrow(corner.x), narrow(corner.y), narrow(corner.z)],
          normal: [
            narrow(self.normal.x),
            narrow(self.normal.y),
            narrow(self.normal.z),
          ],
          color: self.color.map(|channel| narrow(channel * light)),
          surface: Surface::Leaf,
          wind: narrow(self.wind),
          along: [0.0; 3],
        }),
    );
    // Wound to face the way it is lit: the game lights a leaf by its normal from both
    // sides, and a card wound against its normal is dark from everywhere.
    let lies = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
    let wound = if lies.dot(self.normal) >= 0.0 {
      [0, 1, 2, 0, 2, 3]
    } else {
      [0, 2, 1, 0, 3, 2]
    };

    mesh.indices.extend(wound.map(|corner| first + corner));
  }
}
