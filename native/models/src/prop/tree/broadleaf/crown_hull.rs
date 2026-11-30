//! A crown as one closed shell: what stands in for the whole of it on the horizon.

use crate::math::Vec3;
use crate::number::{real, whole};
use crate::shape::{Shape, ball};

/// How many times wider a cone that holds no cluster is opened before the direction is
/// taken to be empty: twice, which bridges a gap between two boughs but not the hollow
/// under a crown.
pub(super) const EMPTY_CONE_WIDENING: f64 = 2.0;

/// The nearest a shell comes to the crown's middle, in metres, where there are no
/// leaves at all (the hollow under a crown): a hand's width, so that its faces there
/// still have area.
const LEAST_REACH: f64 = 0.08;

/// A crown's leaf clusters as seen from its middle, from which shells are drawn round
/// more or fewer of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct CrownHull<'a> {
  /// Where each cluster of leaves is.
  pub(super) leaves: &'a [Vec3],
  /// The crown's middle.
  pub(super) center: Vec3,
  /// How finely a shell is cut: a ball cut this many times.
  pub(super) cuts: u32,
  /// Half the angle of the cone in which a corner of a shell looks for leaves about its
  /// own direction, in degrees: the size of the smallest lump the shell keeps.
  pub(super) cone_degrees: f64,
}

impl CrownHull<'_> {
  /// How far from the crown's middle a shell stands in the direction `toward` (one
  /// metre long) when it holds `inside` (0–1) of the clusters that way: the distance
  /// within which that share of the clusters in a cone about the direction lie. A cone
  /// that holds no cluster is opened wider once; where there are still none (the hollow
  /// under a crown) the shell is drawn in to the middle.
  pub(super) fn reach(&self, toward: Vec3, inside: f64) -> f64 {
    for widening in [1.0, EMPTY_CONE_WIDENING] {
      let cosine = (self.cone_degrees * widening).to_radians().cos();
      let mut reaches: Vec<f64> = self
        .leaves
        .iter()
        .map(|&leaf| leaf - self.center)
        .filter(|from| from.unit_or(Vec3::Y).dot(toward) >= cosine)
        .map(|from| from.dot(toward))
        .collect();

      if reaches.is_empty() {
        continue;
      }

      reaches.sort_by(f64::total_cmp);

      let place = whole(real(reaches.len()) * inside).min(reaches.len() - 1);

      return reaches[place].max(0.0);
    }

    0.0
  }

  /// The closed shell that holds `inside` of the clusters, stood `pad` metres farther
  /// out all round (never nearer the middle than [`LEAST_REACH`], so it is never a point).
  pub(super) fn shell(&self, inside: f64, pad: f64) -> Shape {
    ball(1.0, self.cuts)
      .bent(|toward| self.center + toward * (self.reach(toward, inside) + pad).max(LEAST_REACH))
  }

  /// The shell that holds `inside` of the clusters, stretched about the crown's middle,
  /// each way along each axis by its own amount, until it reaches exactly as far east,
  /// west, north, south and up as `around` does (the corners of the level it
  /// stands in for). A shell of few faces cuts the corners its own corners miss; this
  /// puts its outline back where the crown's is, to each side and above.
  pub(super) fn fitted_shell(&self, inside: f64, around: &[Vec3]) -> Shape {
    let shell = self.shell(inside, 0.0);
    let reach = |points: &[Vec3]| {
      points
        .iter()
        .fold((Vec3::ZERO, Vec3::ZERO), |(low, high), &point| {
          let from = point - self.center;

          (
            Vec3::new(low.x.min(from.x), low.y.min(from.y), low.z.min(from.z)),
            Vec3::new(high.x.max(from.x), high.y.max(from.y), high.z.max(from.z)),
          )
        })
    };
    let (wanted_low, wanted_high) = reach(around);
    let (shell_low, shell_high) = reach(&shell.points);
    let stretch = |from: f64, low: (f64, f64), high: (f64, f64)| {
      let (wanted, has) = if from < 0.0 { low } else { high };

      if has.abs() > f64::MIN_POSITIVE {
        from * wanted / has
      } else {
        from
      }
    };
    let center = self.center;

    shell.bent(|point| {
      let from = point - center;

      center
        + Vec3::new(
          stretch(
            from.x,
            (wanted_low.x, shell_low.x),
            (wanted_high.x, shell_high.x),
          ),
          // Upward only: below its middle the shell keeps its own reach. Stretched down to
          // the lowest leaf as well, an acacia's flat crown stood in at the horizon 13.5%
          // lighter from above than the crown it stands for (the level test allows
          // 12.5%), and a broadleaf's outline barely changed.
          stretch(from.y, (1.0, 1.0), (wanted_high.y, shell_high.y)),
          stretch(
            from.z,
            (wanted_low.z, shell_low.z),
            (wanted_high.z, shell_high.z),
          ),
        )
    })
  }
}
