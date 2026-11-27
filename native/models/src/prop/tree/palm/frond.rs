//! One frond of a coconut palm: a rachis and its leaflets.

use rules::color::{Rgb, scale};

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Mesh, Surface, Vertex};
use crate::number::{index, narrow, nearest, real};

/// Length of the bare stalk at a frond's foot, as a share of its length: a coconut
/// frond's petiole is about a quarter of it.
const STALK: f64 = 0.22;

/// Pairs of leaflets along a frond up close. A coconut frond carries 100 to 130 pairs,
/// 4 cm apart.
const LEAFLET_PAIRS: usize = 110;

/// The fewest pairs of leaflets a frond is drawn with while it still has leaflets:
/// with fewer it is a strip a side.
const FEWEST_PAIRS: usize = 6;

/// Length of the longest leaflets, in metres: 0.9 to 1.3 m on a full-grown palm.
const LEAFLET_LENGTH: f64 = 1.0;

/// Width of a leaflet, in metres: 4 to 6 cm.
const LEAFLET_WIDTH: f64 = 0.05;

/// The share of the longest leaflets' length that those at the frond's foot and at its
/// tip have: a frond's outline is a long oval.
const LEAFLET_ENDS: (f64, f64) = (0.65, 0.3);

/// How far along the leafy part of a frond its longest leaflets are.
const LONGEST_AT: f64 = 0.35;

/// How far a leaflet stands above the plane of its frond on the youngest fronds and
/// how far it hangs below it on the oldest, in degrees: young leaflets are held in a V,
/// old ones hang like a curtain.
const LEAFLET_LIFT_DEGREES: (f64, f64) = (30.0, -65.0);

/// How far forward along the frond a leaflet points, in degrees from square to it.
const LEAFLET_SWEEP_DEGREES: f64 = 22.0;

/// How far a leaflet's outer half bends down from its inner half, as metres of "down"
/// added to each metre: its own weight.
const LEAFLET_DROOP: f64 = 0.5;

/// How wide a leaflet is at its middle, as a share of its width at its foot; from
/// there it tapers to a point.
const LEAFLET_MIDDLE: f64 = 0.85;

/// The share of the rectangle a leaflet is as long and as wide as that the leaflet
/// covers: its inner half nearly all of it, its outer half a triangle.
const LEAFLET_COVER: f64 = 0.69;

/// Joints a frond's rachis is drawn with up close.
const RACHIS_JOINTS: usize = 12;

/// Joints a strip that stands for one side's leaflets would be drawn with up close:
/// twice a rachis's, so that the strips that take over from the last comb of leaflets
/// (from 240 m) still bend with the frond in four pieces, about half the comb's
/// triangles. On the horizon a strip has the rachis's own joints.
const STRIP_JOINTS: usize = 24;

/// Radius of the rachis at the frond's foot, in metres: a coconut petiole is 6 to 8 cm
/// through where it leaves the trunk.
const RACHIS_RADIUS: f64 = 0.035;

/// One frond.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Frond {
  /// Where it leaves the crown.
  pub(super) foot: Vec3,
  /// The level direction it grows in, one metre long.
  pub(super) out: Vec3,
  /// Its length, in metres.
  pub(super) length: f64,
  /// How old it is: 0 the newest, standing upright; 1 the oldest still green, hanging.
  pub(super) age: f64,
  /// How far above level it leaves the crown, in radians.
  pub(super) pitch: f64,
  /// How far it bends down along its length, in radians at the tip.
  pub(super) bend: f64,
  /// Its colour in full light.
  pub(super) color: Rgb,
}

impl Frond {
  /// The rachis as `joints` + 1 points from foot to tip, each with the way the frond
  /// runs there (one metre long): it leaves at its pitch and bends down as the square
  /// of the way out.
  pub(super) fn rachis(&self, joints: usize) -> Vec<(Vec3, Vec3)> {
    let joints = joints.max(1);
    let step = self.length / real(joints);
    let mut at = self.foot;

    (0..=joints)
      .map(|joint| {
        let share = real(joint) / real(joints);
        let angle = self.pitch - self.bend * share * share;
        let heading = self.out * angle.cos() + Vec3::Y * angle.sin();
        let here = at;

        at = at + heading * step;

        (here, heading)
      })
      .collect()
  }

  /// The rachis as a tapering path for a tube.
  pub(super) fn stem(&self, detail: Detail) -> Vec<(Vec3, f64)> {
    let joints = detail.bands(RACHIS_JOINTS);

    self
      .rachis(joints)
      .into_iter()
      .enumerate()
      .map(|(joint, (at, _))| (at, RACHIS_RADIUS * (1.0 - real(joint) / real(joints))))
      .collect()
  }

  /// Length of a leaflet `share` of the way along the frond's leafy part.
  fn leaflet(share: f64) -> f64 {
    let ends = if share < LONGEST_AT {
      LEAFLET_ENDS.0 + (1.0 - LEAFLET_ENDS.0) * share / LONGEST_AT
    } else {
      1.0 - (1.0 - LEAFLET_ENDS.1) * (share - LONGEST_AT) / (1.0 - LONGEST_AT)
    };

    LEAFLET_LENGTH * ends
  }

  /// Adds the frond's leaflets to `mesh`. Up close every leaflet is a bent, pointed
  /// strip; each coarser rung has half as many, each twice as wide. Once fewer than
  /// [`FEWEST_PAIRS`] would be left (from 240 m) and on the horizon, the leaflets of
  /// each side are one strip along the rachis, as wide as the leaflets are long times
  /// the share of it they cover; `widened` then makes it stand for that many fronds.
  pub(super) fn add_leaflets(&self, mesh: &mut Mesh, detail: Detail, top: f64, widened: f64) {
    let side = Vec3::new(-self.out.z, 0.0, self.out.x);
    let lift = (LEAFLET_LIFT_DEGREES.0
      + (LEAFLET_LIFT_DEGREES.1 - LEAFLET_LIFT_DEGREES.0) * self.age)
      .to_radians();
    let sweep = LEAFLET_SWEEP_DEGREES.to_radians();
    // Half as many leaflets on each coarser rung, each twice as wide, for as long as
    // there are enough of them to be a comb.
    let leaflets = nearest(real(LEAFLET_PAIRS) * detail.quality / detail.coarsening());
    let fine = detail.lod != Lod::Horizon && leaflets >= FEWEST_PAIRS;
    let pairs = if fine {
      leaflets
    } else if detail.lod == Lod::Horizon {
      detail.bands(RACHIS_JOINTS)
    } else {
      detail.bands(STRIP_JOINTS)
    };
    let rachis = self.rachis(pairs.max(RACHIS_JOINTS));
    let spacing = self.length * (1.0 - STALK) / real(pairs);
    // The width that keeps the frond's cover whatever the number of leaflets, never
    // more than leaves a slit of sky to the next.
    let width =
      (LEAFLET_WIDTH * real(LEAFLET_PAIRS) / real(pairs.max(1))).min(spacing * MOST_COVER);
    // The share of a frond's blade its leaflets cover: what a strip that stands for
    // them all must cover too.
    let cover = LEAFLET_COVER * (width / spacing.max(f64::MIN_POSITIVE)).min(MOST_COVER);
    let place = |share: f64| {
      let along = (STALK + (1.0 - STALK) * share) * real(rachis.len() - 1);
      let joint = crate::number::whole(along).min(rachis.len() - 2);
      let (from, heading) = rachis[joint];
      let (to, _) = rachis[joint + 1];

      (from.lerp(to, along - real(joint)), heading)
    };
    let mut corner = |at: Vec3, normal: Vec3, light: f64| {
      mesh.vertices.push(Vertex {
        position: [narrow(at.x), narrow(at.y), narrow(at.z)],
        normal: [narrow(normal.x), narrow(normal.y), narrow(normal.z)],
        color: scale(self.color, light).map(narrow),
        surface: Surface::Leaf,
        wind: narrow((at.y / top).clamp(0.0, 1.0).powi(2)),
        along: [0.0; 3],
      });

      index(mesh.vertices.len() - 1)
    };

    for hand in [1.0, -1.0] {
      let mut strip: Vec<(u32, u32)> = Vec::new();

      // Far strips begin at the frond's foot, a stalk's width wide, so that the bare
      // stalk is not lost with the rachis (on the horizon it is too thin to count).
      let with_stalk = !fine && detail.lod != Lod::Horizon;

      for pair in 0..=pairs + usize::from(with_stalk) {
        if fine && pair == pairs {
          break;
        }

        let stalk = with_stalk && pair == 0;
        let share = if fine {
          (real(pair) + 0.5) / real(pairs)
        } else {
          real(pair.saturating_sub(usize::from(with_stalk))) / real(pairs)
        };
        let (base, heading) = if stalk {
          rachis[0]
        } else {
          place(share.min(1.0))
        };
        let up = (Vec3::Y - heading * heading.y).unit_or(self.out);
        let line =
          ((side * hand) * lift.cos() + up * lift.sin()) * sweep.cos() + heading * sweep.sin();
        let length = Self::leaflet(share);
        let normal = (up + Vec3::Y).unit_or(Vec3::Y);
        let hung = (line - Vec3::Y * LEAFLET_DROOP).unit_or(line);

        if fine {
          // A leaflet: two corners at its foot, two at its middle, one at its point.
          let half = heading * (width / 2.0);
          let middle = base + line * (length / 2.0);
          let a = corner(base - half, normal, INNER_LIGHT);
          let b = corner(base + half, normal, INNER_LIGHT);
          let c = corner(middle + half * LEAFLET_MIDDLE, normal, 1.0);
          let d = corner(middle - half * LEAFLET_MIDDLE, normal, 1.0);
          let e = corner(middle + hung * (length / 2.0), normal, 1.0);

          // Wound to face the way it is lit: up and out, whichever side of the rachis
          // it is on.
          if heading.cross(line).dot(normal) >= 0.0 {
            mesh.indices.extend([a, b, c, a, c, d, d, c, e]);
          } else {
            mesh.indices.extend([a, c, b, a, d, c, d, e, c]);
          }
        } else {
          // One strip a side: its inner edge on the rachis, its outer where the
          // leaflets' cover would end.
          let reach = if stalk {
            RACHIS_RADIUS * 2.0
          } else {
            length * cover
          } * widened;
          let inner = corner(base, normal, INNER_LIGHT);
          let outer = if detail.lod == Lod::Horizon {
            corner(
              base + line * (reach * STAND_IN_LEVEL) - Vec3::Y * (reach * (1.0 - STAND_IN_LEVEL)),
              normal,
              1.0,
            )
          } else {
            corner(
              base + line * (reach / 2.0) + hung * (reach / 2.0),
              normal,
              1.0,
            )
          };

          if let Some(&(before_inner, before_outer)) = strip.last() {
            if heading.cross(line).dot(normal) >= 0.0 {
              mesh.indices.extend([
                before_inner,
                inner,
                outer,
                before_inner,
                outer,
                before_outer,
              ]);
            } else {
              mesh.indices.extend([
                before_inner,
                outer,
                inner,
                before_inner,
                before_outer,
                outer,
              ]);
            }
          }

          strip.push((inner, outer));
        }
      }
    }
  }
}

/// The share of a strip's width that lies out along its leaflets' line on the horizon,
/// the rest hanging straight down. The few wide strips that stand for a whole crown do
/// not overlap one another seen from above as its many fronds do; hanging a quarter of their
/// width takes from the view from above what that overlap took.
const STAND_IN_LEVEL: f64 = 0.76;

/// How bright a leaflet is at the rachis beside its outer half: the frond's own shade.
const INNER_LIGHT: f64 = 0.75;

/// The most of the gap to the next leaflet that a leaflet's width may take, however
/// few leaflets a level draws: a frond is a comb, and a slit of sky always shows.
const MOST_COVER: f64 = 0.85;
