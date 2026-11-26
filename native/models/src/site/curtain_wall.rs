//! The wall round a settlement.

use crate::detail::{Detail, Modelled};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::model::{Collider, Model};
use crate::number::{nearest, real};
use crate::shape::Lattice;

/// Height of a battlement's parapet above the wall's top, in metres: waist high. Same
/// value as a tower's in the buildings' roofs.
const PARAPET_HEIGHT: f64 = 0.9;

/// Height of a merlon above the parapet, in metres.
const MERLON_HEIGHT: f64 = 0.9;

/// Width of a merlon and of the gap beside it, in metres: castle merlons run 1.2 to
/// 1.5 m with gaps of 0.6 to 0.9.
const MERLON: (f64, f64) = (1.3, 0.8);

/// Thickness of the parapet, in metres. The rest of the wall's top is the wall-walk.
const PARAPET_THICKNESS: f64 = 0.45;

/// How far the wall's footing goes below the ground, in metres, so no daylight shows
/// under it on a slope.
const FOOTING: f64 = 0.6;

/// A wall round a rectangle of ground, with one stretch of its south side left open for
/// a gate or a gatehouse. All measures are metres; the rectangle is over the wall's
/// outside faces, its middle at the origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurtainWall {
  /// Half its size along x.
  pub half_width: f64,
  /// Half its size along z.
  pub half_depth: f64,
  /// Height of the wall to its walk, in metres.
  pub height: f64,
  /// Its thickness.
  pub thickness: f64,
  /// The stretch of the south side left open, as its two ends along x.
  pub gap: (f64, f64),
  /// True for a parapet with merlons along the outside of the top.
  pub toothed: bool,
  /// Colour of the stone, as three sRGB bytes.
  pub stone: [u8; 3],
}

impl CurtainWall {
  /// The wall's four sides as collision outlines, the south one broken at the gap.
  #[must_use]
  pub fn colliders(&self) -> Vec<Collider> {
    let (w, d, t) = (self.half_width, self.half_depth, self.thickness / 2.0);
    let west_run = (self.gap.0 + w) / 2.0;
    let east_run = (w - self.gap.1) / 2.0;

    vec![
      Collider::rect(0.0, -d + t, w, t, self.height),
      Collider::rect(-w + t, 0.0, t, d, self.height),
      Collider::rect(w - t, 0.0, t, d, self.height),
      Collider::rect(-w + west_run, d - t, west_run, t, self.height),
      Collider::rect(w - east_run, d - t, east_run, t, self.height),
    ]
  }
}

impl Modelled for CurtainWall {
  fn model(&self, detail: Detail) -> Model {
    let (w, d, t) = (self.half_width, self.half_depth, self.thickness);
    let top = self.height
      + if self.toothed {
        PARAPET_HEIGHT + MERLON_HEIGHT
      } else {
        0.0
      };
    let gaps_from = self.height + PARAPET_HEIGHT;
    let parapet = PARAPET_THICKNESS.min(t);
    // A gap reads as a gap only when it is two features wide; from the horizon the
    // parapet is drawn plain.
    let toothed = self.toothed && detail.shows(MERLON.1 / 2.0);
    let gaps = |half: f64| -> Vec<(f64, f64)> {
      let count = if toothed {
        nearest(half * 2.0 / (MERLON.0 + MERLON.1))
      } else {
        0
      };

      (0..count)
        .map(|at| {
          let middle = -half + half * 2.0 * (real(at) + 0.5) / real(count);

          (middle - MERLON.1 / 2.0, middle + MERLON.1 / 2.0)
        })
        .collect()
    };
    let (gaps_x, gaps_z) = (gaps(w), gaps(d));
    let mut xs = vec![
      -w,
      -w + parapet,
      -w + t,
      w - t,
      w - parapet,
      w,
      self.gap.0,
      self.gap.1,
    ];
    let mut zs = vec![-d, -d + parapet, -d + t, d - t, d - parapet, d];

    xs.extend(gaps_x.iter().flat_map(|&(from, to)| [from, to]));
    zs.extend(gaps_z.iter().flat_map(|&(from, to)| [from, to]));

    let mut ring = Lattice::new(&xs, &[-FOOTING, self.height, gaps_from, top], &zs);
    let (all_x, all_z) = ((-w, w), (-d, d));
    // Each side: the wall itself, and along its outside edge the parapet above it.
    let sides = [
      (all_x, (-d, -d + t), all_x, (-d, -d + parapet)),
      (all_x, (d - t, d), all_x, (d - parapet, d)),
      ((-w, -w + t), all_z, (-w, -w + parapet), all_z),
      ((w - t, w), all_z, (w - parapet, w), all_z),
    ];

    for (wall_x, wall_z, parapet_x, parapet_z) in sides {
      ring.fill(wall_x, (-FOOTING, self.height), wall_z);

      if toothed {
        ring.fill(parapet_x, (self.height, top), parapet_z);
      }
    }

    for &gap in &gaps_x {
      ring.cut(gap, (gaps_from, top), (-d, -d + parapet));
      ring.cut(gap, (gaps_from, top), (d - parapet, d));
    }

    for &gap in &gaps_z {
      ring.cut((-w, -w + parapet), (gaps_from, top), gap);
      ring.cut((w - parapet, w), (gaps_from, top), gap);
    }

    // The gateway is cut through the whole height of the south side.
    ring.cut(self.gap, (-FOOTING, top), (d - t, d));

    let mut model = Model::new();
    let stone = Paint::new(self.stone, crate::mesh::Surface::Masonry).mottled(STONE_MOTTLE);

    model.solid.add(
      &ring.skin(Vec3::new).shape_of(|_| true),
      &stone,
      Shading::Flat,
    );
    model.colliders = self.colliders();
    model
  }
}

/// How far the wall's stone wanders in colour from block to block, as a share.
const STONE_MOTTLE: f64 = 0.06;
