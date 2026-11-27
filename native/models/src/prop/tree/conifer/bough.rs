//! One bough of a conifer: its line, its branchlets and their needles.

use rules::color::{Rgb, lerp, scale};
use world::rng::Mulberry32;

use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::number::{nearest, real, whole};
use crate::prop::tree::chance::between;
use crate::prop::tree::leaf::Leaf;

use super::frond::{Carried, add_frond};
use super::kind::Conifer;

/// The share of a bough's length, from the trunk, that is bare of branchlets: a fir's
/// or a spruce's needles last seven to ten years, and on a bough in the open the old
/// shoots near the trunk still carry them, dark in the crown's shade; only where the
/// bough leaves the trunk is it bare.
pub(super) const BARE_SHARE: f64 = 0.08;

/// The share of a bough's length that bears needles: all but [`BARE_SHARE`].
pub(super) const NEEDLED: f64 = 1.0 - BARE_SHARE;

/// How far forward along its bough a branchlet points, in degrees from the bough's
/// line: conifer branchlets leave at 50 to 60 degrees.
const BRANCHLET_DEGREES: f64 = 55.0;

/// [`BRANCHLET_DEGREES`] in radians.
const BRANCHLET_ANGLE: f64 = BRANCHLET_DEGREES * std::f64::consts::PI / 180.0;

/// How far forward along its branchlet a twig points, in degrees from the branchlet's
/// line.
const TWIG_DEGREES: f64 = 50.0;

/// How branchlets shorten toward a bough's tip: their length goes as the way left to
/// the tip to this power, which rounds the bough's end.
const BRANCHLET_TAPER: f64 = 0.7;

/// The shortest a branchlet is, as a multiple of a twig's length: at a bough's tip a
/// branchlet is one twig.
const SHORTEST_BRANCHLET: f64 = 1.0;

/// How much one branchlet's length differs from the next, either way.
const VARIETY: f64 = 0.15;

/// How much brighter the twigs at a branchlet's end are than those at its foot: the
/// year's growth is paler than old needles.
pub(super) const TIP_LIGHT: f64 = 1.25;

/// How bright the needles nearest the trunk are beside those at a bough's end: the
/// crown shades its own inside, which reads as a dark, needled core.
pub(super) const INNER_LIGHT: f64 = 0.4;

/// How much of a needle card's lighting normal is "up" and how much "out from the
/// trunk". Same values as the `0.8` and `0.6` in `bough` in
/// `renderer/models/foliage.js`.
pub(super) const NORMAL_UP_AND_OUT: (f64, f64) = (0.8, 0.6);

/// How far the wind moves needles at a bough's foot beside those at its tip, at the
/// same height: a bough is held at the trunk and whips at its end.
pub(super) const FOOT_WIND: f64 = 0.4;

/// One bough.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Bough {
  /// Where it leaves the trunk.
  pub(super) foot: Vec3,
  /// The level direction it grows in, one metre long.
  pub(super) out: Vec3,
  /// Its length, in metres.
  pub(super) length: f64,
  /// How far above level it leaves the trunk, in radians.
  pub(super) pitch: f64,
  /// How far up the crown it is, 0–1.
  pub(super) rise: f64,
}

/// How a bough's needles are drawn at one level of detail.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Needles {
  /// Every twig of the last years a card of its own, along both sides of every
  /// branchlet.
  Twigs,
  /// Every drawn branchlet as two cards: one in the bough's plane, one standing off
  /// it. One branchlet is drawn for every `thin` the bough grows (never fewer than a
  /// pair), and its cards are given the area of all those it stands for.
  Sprays {
    /// How many times farther apart the drawn branchlets are than the grown ones.
    thin: f64,
  },
}

impl Bough {
  /// The point `share` of the way along the bough (0 at the trunk, 1 at its tip) and
  /// the way it runs there, one metre long. It leaves at its pitch, sags as the square
  /// of the way out (a loaded cantilever) and turns up near its tip (as the fourth
  /// power, so only the last third lifts).
  pub(super) fn at(&self, kind: &Conifer, share: f64) -> (Vec3, Vec3) {
    let place = |share: f64| {
      let lift = self.pitch.sin() * share - kind.sag * share * share + kind.upturn * share.powi(4);

      self.foot + (self.out * (self.pitch.cos() * share) + Vec3::Y * lift) * self.length
    };
    let step = 1.0 / real(FINE_STEPS);

    (
      place(share),
      (place(share + step) - place(share - step)).unit_or(self.out),
    )
  }

  /// The level direction square to the bough: its left.
  fn side(&self) -> Vec3 {
    Vec3::new(-self.out.z, 0.0, self.out.x)
  }

  /// Length of the branchlet that leaves `share` of the way along the bough.
  fn branchlet(&self, kind: &Conifer, share: f64) -> f64 {
    (self.length * kind.branchlet_share * (1.0 - share).powf(BRANCHLET_TAPER))
      .max(kind.twig * SHORTEST_BRANCHLET)
  }

  /// Width of the bough's needles across it at `share` of the way along: both
  /// branchlets and their twigs.
  pub(super) fn width(&self, kind: &Conifer, share: f64) -> f64 {
    2.0 * (self.branchlet(kind, share) + kind.twig) * BRANCHLET_ANGLE.sin()
  }

  /// How many pairs of branchlets are drawn when the needles are drawn as `needles`,
  /// and how many times wider than a grown branchlet's their cards are made. Drawn as
  /// sprays, a pair is drawn for every `thin` grown pairs (never fewer than one pair),
  /// and each drawn spray has the needles of all those it stands for: its cards are
  /// widened by what all the grown branchlets carry over what the drawn ones would.
  fn sprays(&self, kind: &Conifer, needles: Needles) -> (usize, f64) {
    let grown = whole(self.length * NEEDLED / kind.branchlet_spacing).max(1);

    match needles {
      Needles::Twigs => (grown, 1.0),
      Needles::Sprays { thin } => {
        let pairs = nearest(real(grown) / thin).clamp(1, grown);
        let carried = |count: usize| -> f64 {
          (0..count)
            .map(|at| areas(kind, self.branchlet(kind, share_of(at, count))).0)
            .sum()
        };

        (
          pairs,
          carried(grown) / carried(pairs).max(f64::MIN_POSITIVE),
        )
      }
    }
  }

  /// How far past the bough's tip its last branchlet's twigs reach, along the bough,
  /// in metres.
  pub(super) fn reach_past_tip(&self, kind: &Conifer) -> f64 {
    spray_reach(kind, self.branchlet(kind, 1.0)) * BRANCHLET_ANGLE.cos()
  }

  /// Adds the bough's needles to `mesh`, drawn as `needles` says, coloured from
  /// `colors` (at its foot and at its end).
  pub(super) fn add_needles(
    &self,
    mesh: &mut Mesh,
    kind: &Conifer,
    needles: Needles,
    colors: (Rgb, Rgb),
    rng: &mut Mulberry32,
  ) {
    let side = self.side();
    let (pairs, widened) = self.sprays(kind, needles);
    let kind = &Conifer {
      needle: kind.needle * widened,
      ..*kind
    };
    let lit = (Vec3::Y * NORMAL_UP_AND_OUT.0 + self.out * NORMAL_UP_AND_OUT.1).unit_or(Vec3::Y);
    let rank = kind.rank_degrees.to_radians();

    // A bough drawn with a single pair of sprays is one spray lying along it.
    if pairs == 1 && matches!(needles, Needles::Sprays { .. }) {
      let (flat, stood) = areas(kind, self.branchlet(kind, share_of(0, 1)));

      add_frond(
        self,
        mesh,
        kind,
        Carried {
          flat: 2.0 * flat,
          stood: 2.0 * stood,
        },
        colors,
      );

      return;
    }

    // The stretch of bough each drawn pair of branchlets grows from, in metres.
    let stretch = self.length * NEEDLED / real(pairs);

    for branchlet in 0..pairs * 2 {
      // Both sides draw their random numbers whether or not they are drawn, so that
      // every level of detail grows the same bough.
      let vary = between(rng, 1.0 - VARIETY, 1.0 + VARIETY);

      let share = share_of(branchlet / 2, pairs);
      let (from, forward) = self.at(kind, share);
      let hand = if branchlet.is_multiple_of(2) {
        1.0
      } else {
        -1.0
      };
      let along = (forward * BRANCHLET_ANGLE.cos() + side * (hand * BRANCHLET_ANGLE.sin())
        - Vec3::Y * kind.hang)
        .unit_or(forward);
      let length = self.branchlet(kind, share) * vary;
      let up = (Vec3::Y - along * along.y).unit_or(Vec3::Y);
      let across = along.cross(up);
      let light = INNER_LIGHT + (1.0 - INNER_LIGHT) * share;
      let wind =
        (from.y / kind.height).clamp(0.0, 1.0).powi(2) * (FOOT_WIND + (1.0 - FOOT_WIND) * share);
      let mut card = |base: Vec3, along: Vec3, face: Vec3, length: f64, width: f64, tone: f64| {
        Leaf {
          base,
          along,
          face,
          length,
          width,
          fold: 0.0,
          normal: lit,
          color: scale(lerp(colors.0, colors.1, share), tone),
          wind,
        }
        .add_to(mesh);
      };

      match needles {
        Needles::Sprays { .. } => {
          // One card in the bough's plane and one standing off it, each with the area
          // of the twig cards it stands for. Each is cut to the stretch of bough its
          // branchlets grow from: the flat one runs out along the branchlet as far as
          // its twigs reach and along the bough as far as it takes to have its area,
          // and the standing one stands along the bough halfway out, as high as it
          // takes. However few the sprays, they then fill the band the branchlets fill
          // and reach no farther out from the bough or above it.
          let (flat, stood) = areas(kind, length);
          let reach = spray_reach(kind, length);
          let out = reach * BRANCHLET_ANGLE.sin();
          // A spray's twigs lie over one another in the bough's plane as a haze of
          // cards does: of the band they fill they cover 1 - exp(-area / band)
          // (Beer's law), which is what its card covers, so that sprays seen from
          // above cover what the twigs they stand for do; never more than its stretch.
          // And it narrows outward as its twigs shorten toward the branchlet's tip:
          // its outer edge is (1 - TWIG_SHORTENING) of its inner.
          let band = out * stretch;
          let covered = band * (1.0 - (-flat / band.max(f64::MIN_POSITIVE)).exp());
          let narrows = 1.0 - TWIG_SHORTENING;
          let span = (2.0 * covered / ((1.0 + narrows) * out).max(f64::MIN_POSITIVE)).min(stretch);
          // (Nor taller than its twigs stand off the bough, for the same reason.)
          let standing = kind.twig * (1.0 - TWIG_SHORTENING / 2.0) * rank.sin().abs();
          let height = (stood / span.max(f64::MIN_POSITIVE)).min(standing);
          let tone = light * (1.0 + TIP_LIGHT) / 2.0;
          let lights = [light, tone, light * TIP_LIGHT, tone];
          // Its foot runs along the bough itself, from where its stretch begins to
          // where it ends, so that it lies on the bough's sagging line and not on a
          // tangent standing clear of it (and of the snow lying on it) at both ends.
          let half_share = span / 2.0 / self.length.max(f64::MIN_POSITIVE);
          let (back, ahead) = (
            self.at(kind, share - half_share).0,
            self.at(kind, share + half_share).0,
          );
          let out_by = |by: f64| along * (reach * by);
          let lifted = up * (rank.signum() * height);
          let spray = Leaf {
            base: from,
            along,
            face: up,
            length: reach,
            width: 0.0,
            fold: 0.0,
            normal: lit,
            color: lerp(colors.0, colors.1, share),
            wind,
          };

          spray.add_corners(
            mesh,
            [
              back,
              ahead,
              ahead.lerp(back, (1.0 - narrows) / 2.0) + out_by(1.0),
              back.lerp(ahead, (1.0 - narrows) / 2.0) + out_by(1.0),
            ],
            lights,
          );
          spray.add_corners(
            mesh,
            [
              back + out_by(0.5),
              ahead + out_by(0.5),
              ahead + out_by(0.5) + lifted,
              back + out_by(0.5) + lifted,
            ],
            [tone; 4],
          );
        }
        Needles::Twigs => {
          // The branchlet's own needles, then its twigs all the way along.
          card(from, along, up, length, 2.0 * kind.needle, light);

          let twigs = whole(length / kind.twig_spacing).max(1);
          let lean = TWIG_DEGREES.to_radians();
          let off = up * rank.signum();

          for twig in 0..twigs * RANKS {
            let far = (real(twig / RANKS) + 0.5) / real(twigs);
            // Left, right, and off the bough's plane: the third rank is what closes a
            // crown seen from the side.
            let (out, face) = match twig % RANKS {
              0 => (across, up),
              1 => (-across, up),
              _ => (off, across),
            };
            let lean = if twig % RANKS == 2 { rank.abs() } else { lean };
            let line = (along * lean.cos() + out * lean.sin()).unit_or(along);
            let face = (face - line * line.dot(face)).unit_or(up);

            card(
              from + along * (length * far),
              line,
              face,
              kind.twig * (1.0 - far * TWIG_SHORTENING),
              2.0 * kind.needle,
              light * (1.0 + (TIP_LIGHT - 1.0) * far),
            );
          }
        }
      }
    }
  }
}

/// Ranks a branchlet's twigs stand in: left, right and off the bough's plane.
const RANKS: usize = 3;

/// How finely a bough's line is stepped to find the way it runs: a hundredth of its
/// length either side of a point.
const FINE_STEPS: usize = 100;

/// How much shorter the twigs at a branchlet's end are than those at its foot, as a
/// share: the youngest twigs have a year's growth, the oldest two or three.
const TWIG_SHORTENING: f64 = 0.5;

/// Where branchlet number `at` of `count` along one side leaves the bough, as a share
/// of the bough's length: evenly along its needled part.
fn share_of(at: usize, count: usize) -> f64 {
  BARE_SHARE + NEEDLED * (real(at) + 0.5) / real(count.max(1))
}

/// What a branchlet `length` metres long carries: the area of the cards in the bough's
/// plane (its own needles and its twigs to left and right) and of those standing off
/// it (the third rank), in square metres. A twig's card is a kite as long as the twig
/// and two needles wide; twigs shorten along the branchlet, so the mean one is this
/// share of the first.
fn areas(kind: &Conifer, length: f64) -> (f64, f64) {
  let twigs = real(whole(length / kind.twig_spacing).max(1));
  let rank = twigs * kind.twig * (1.0 - TWIG_SHORTENING / 2.0) * kind.needle;

  (length * kind.needle + 2.0 * rank, rank)
}

/// How far out along its line a branchlet `length` metres long reaches with its last
/// twigs: what the card that stands for it is as long as.
fn spray_reach(kind: &Conifer, length: f64) -> f64 {
  length + kind.twig * TWIG_DEGREES.to_radians().cos()
}
