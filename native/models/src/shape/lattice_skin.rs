//! The surface of a lattice: every face between a solid cell and an empty one.

use crate::math::Vec3;
use crate::number::index;

use super::block::BOX_FACES;
use super::lattice::Lattice;
use super::shape::Shape;

/// Which way a face of a lattice looks, along the lattice's own axes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LatticeSide {
  /// Toward lesser `u`.
  LowU,
  /// Toward greater `u`.
  HighU,
  /// Toward lesser `v`.
  LowV,
  /// Toward greater `v`.
  HighV,
  /// Toward lesser `w`.
  LowW,
  /// Toward greater `w`.
  HighW,
}

/// The six sides in the order of the box faces they are drawn with, each with the step
/// to the neighbouring cell on that side.
const SIDES: [(LatticeSide, [isize; 3]); 6] = [
  (LatticeSide::LowU, [-1, 0, 0]),
  (LatticeSide::HighU, [1, 0, 0]),
  (LatticeSide::LowV, [0, -1, 0]),
  (LatticeSide::HighV, [0, 1, 0]),
  (LatticeSide::LowW, [0, 0, -1]),
  (LatticeSide::HighW, [0, 0, 1]),
];

/// One face of a lattice's surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatticeFace {
  /// Its four corners as positions in the skin's points, counter-clockwise seen from
  /// outside.
  pub corners: [u32; 4],
  /// Which way it looks.
  pub side: LatticeSide,
  /// The middle of the solid cell it belongs to, as (`u`, `v`, `w`) on the lattice's
  /// axes: what a painter tells an outside wall from a window reveal by.
  pub cell: [f64; 3],
}

/// The surface of a lattice, mapped into space but not yet painted.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LatticeSkin {
  /// Every grid point a face touches, in metres.
  pub points: Vec<Vec3>,
  /// Every face between a solid cell and an empty one.
  pub faces: Vec<LatticeFace>,
}

impl Lattice {
  /// The surface of the lattice. `map` carries a grid point (`u`, `v`, `w`) to where it
  /// stands in the model; it must keep the axes right-handed (`u` × `v` along `w`), as
  /// east-up-south and angle-height-radius both are. Every point comes from the grid, so
  /// the surface of a lattice whose solid cells form a closed body is closed.
  #[must_use]
  pub fn skin(&self, map: impl Fn(f64, f64, f64) -> Vec3) -> LatticeSkin {
    let [across, up, deep] = self.cells();
    let points_u = self.us.len();
    let mut slot: Vec<u32> = vec![u32::MAX; points_u * self.vs.len() * self.ws.len()];
    let mut skin = LatticeSkin::default();
    let step = |at: usize, by: isize| at.checked_add_signed(by).unwrap_or(usize::MAX);
    let signed = |at: usize| isize::try_from(at).unwrap_or(isize::MAX);

    for k in 0..deep {
      for j in 0..up {
        for i in 0..across {
          if !self.is_solid(signed(i), signed(j), signed(k)) {
            continue;
          }

          let next_u = self
            .us
            .get(i + 1)
            .copied()
            .unwrap_or(self.us[0] + self.turn.unwrap_or(0.0));
          let cell = [
            (self.us[i] + next_u) / 2.0,
            (self.vs[j] + self.vs[j + 1]) / 2.0,
            (self.ws[k] + self.ws[k + 1]) / 2.0,
          ];

          for (face, (side, [di, dj, dk])) in SIDES.iter().enumerate() {
            if self.is_solid(signed(i) + di, signed(j) + dj, signed(k) + dk) {
              continue;
            }

            let corners = BOX_FACES[face].map(|corner| {
              let bit = |at: u32| isize::from(corner >> at & 1 == 1);
              let (pu, pv, pw) = (step(i, bit(0)) % points_u, step(j, bit(1)), step(k, bit(2)));
              let at = pu + points_u * (pv + self.vs.len() * pw);

              if slot[at] == u32::MAX {
                slot[at] = index(skin.points.len());
                skin.points.push(map(self.us[pu], self.vs[pv], self.ws[pw]));
              }

              slot[at]
            });

            skin.faces.push(LatticeFace {
              corners,
              side: *side,
              cell,
            });
          }
        }
      }
    }

    skin
  }
}

impl LatticeSkin {
  /// The faces `pick` chooses, as a shape that shares the skin's points, ready to be lit
  /// and painted. Painting every face exactly once, in as many shapes as there are
  /// paints, gives back the whole closed surface.
  #[must_use]
  pub fn shape_of(&self, pick: impl Fn(&LatticeFace) -> bool) -> Shape {
    let mut shape = Shape::new();
    let mut slot: Vec<u32> = vec![u32::MAX; self.points.len()];

    for face in self.faces.iter().filter(|face| pick(face)) {
      let [a, b, c, d] = face.corners.map(|corner| {
        let at = crate::number::place(corner);

        if slot[at] == u32::MAX {
          slot[at] = shape.point(self.points[at]);
        }

        slot[at]
      });

      shape.quad(a, b, c, d);
    }

    shape
  }
}
