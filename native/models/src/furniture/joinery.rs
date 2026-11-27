//! The moves of a joiner and a turner: faces made up of boards, turned legs and round
//! bodies, each cut as finely as the level of detail is worth.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::number::{nearest, real};
use crate::shape::lathe;

use super::across::Across;
use super::form::{Ring, loft, smoothed};
use super::kit::Kit;

/// The gap between two boards of a face, in metres: boards shrink across the grain by
/// a few millimetres as they season, and the joints open.
pub(super) const BOARD_GAP: f64 = 0.004;

/// How many of the smallest shown features a board's width must be for a face to be
/// built board by board: four, so each board is a few pixels wide and its colour reads.
const BOARD_SEEN: f64 = 4.0;

/// How much lighter and darker than their paint alternate boards of a face are, as a
/// share: boards from different planks season to different browns.
const BOARD_TONES: f64 = 0.04;

/// The fewest sides a round thing is given once it is cut coarser than up close. A
/// square section set corner-on is exactly as wide as the round it stands for seen from
/// the south and from the east, so a leg keeps its outline; a triangle is a quarter
/// narrower from one side than from the other.
const FEWEST_FAIR_SIDES: usize = 4;

/// The fewest sides a round thing is given when it is wide enough to be seen as a disc
/// from above: eight cover nine tenths of the circle they stand for, where four cover
/// under two thirds.
const FEWEST_BROAD_SIDES: usize = 8;

/// The stock quality, at which a lump is cut as often as its builder asks.
const STOCK_QUALITY: f64 = 1.0;

/// How many points a turner's curve is given between two callipered marks, up close.
const CURVE_STEPS: usize = 3;

/// A count of sides made even where it is fewer than the `near` count a thing has up
/// close. A round thing of an odd number of sides is wider on one side of its axis
/// than on the other, and a thin one then shows or hides by which side a pixel falls.
fn evened(sides: usize, near: usize) -> usize {
  if sides < near {
    sides + sides % 2
  } else {
    sides
  }
}

impl Kit {
  /// How many sides to give something round that has `near` up close, never fewer than
  /// keep its outline (see [`FEWEST_FAIR_SIDES`]).
  pub(super) fn fair_sides(&self, near: usize) -> usize {
    evened(self.detail.sides(near), near).max(FEWEST_FAIR_SIDES.min(near))
  }

  /// How many sides to give something round that is `radius` metres at its widest and
  /// has `near` sides up close. A thing wide enough to be seen as a disc at this level
  /// (two of the smallest shown features across)
  /// is never given fewer than [`FEWEST_BROAD_SIDES`]; a thin one, never fewer than
  /// [`FEWEST_FAIR_SIDES`].
  pub(super) fn round_sides(&self, near: usize, radius: f64) -> usize {
    let fewest = if self.shows(radius) {
      FEWEST_BROAD_SIDES
    } else {
      FEWEST_FAIR_SIDES
    };

    evened(self.detail.sides(near), near).max(fewest.min(near))
  }

  /// How a row of `count` like parts set `pitch` metres apart is built at this level:
  /// how many of them, and how many times wider each is made. Up close it is every
  /// part at its own width. Where two neighbours could no longer be told apart, every
  /// second, third or further one is built and made that much wider, so the row covers
  /// what it did and keeps its colour while its triangles fall away: the staves of a
  /// rack, the rungs of a ladder, the spokes of a wheel. Never fewer than one.
  pub(super) fn thinned(&self, count: usize, pitch: f64) -> (usize, f64) {
    let mut every = 1;

    while every < count && !self.shows(pitch * real(every)) {
      every += 1;
    }

    let built = nearest(real(count) / real(every)).max(1).min(count.max(1));

    (built, real(count.max(1)) / real(built))
  }

  /// How many times to cut a lump finer when it is cut `near` times up close at the
  /// stock quality: one fewer per level, as [`Detail::cuts`], and one fewer again at
  /// under the stock quality, since each cut is a fourfold step and nothing between
  /// would answer to the setting.
  pub(super) fn lump_cuts(&self, near: u32) -> u32 {
    let lean = u32::from(self.detail.quality < STOCK_QUALITY);

    self.detail.cuts(near).saturating_sub(lean)
  }

  /// Adds a face made up of boards: a box `size` (width, height, depth) metres with the
  /// middle of its foot at `at`, cut into boards about `board` metres wide laid side by
  /// side along `across`, with a seasoning gap between them. Where the gaps are too
  /// small to be seen it is one board.
  pub(super) fn planks(
    &mut self,
    paint: &Paint,
    size: [f64; 3],
    at: Vec3,
    across: Across,
    board: f64,
  ) {
    let measure = across.measure();
    let span = size[measure];
    let jointed = self.shows(BOARD_GAP);
    // Where the joints themselves are too fine to see, the boards still show as
    // boards by their colour, down to a quarter of a board's width.
    let count = if jointed || self.shows(board / BOARD_SEEN) {
      nearest(span / board).max(1)
    } else {
      1
    };
    let each = span / real(count);

    for plank in 0..count {
      let along = each * (real(plank) + 0.5) - span / 2.0;
      let mut one = size;
      let gap = if count > 1 && jointed { BOARD_GAP } else { 0.0 };

      one[measure] = each - gap;

      let by = match across {
        Across::X => Vec3::X * along,
        // A box is measured from its foot, not its middle.
        Across::Y => Vec3::Y * (along + span / 2.0 - one[measure] / 2.0),
        Across::Z => Vec3::Z * along,
      };
      // No two boards of a face are quite one colour.
      let tone = if plank % 2 == 0 {
        1.0 + BOARD_TONES
      } else {
        1.0 - BOARD_TONES
      };
      let toned = if count > 1 { paint.toned(tone) } else { *paint };

      if jointed {
        self.worn(&toned, one, at + by);
      } else {
        self.block(&toned, one, at + by);
      }
    }
  }

  /// Adds something turned on a lathe to a smooth outline: `marks` are the diameters a
  /// turner callipers, each (share of `size.0`, the radius; share of `size.1`, the
  /// height), and the curve runs smoothly through them. `at` is where its axis stands.
  pub(super) fn spindle(
    &mut self,
    paint: &Paint,
    marks: &[(f64, f64)],
    size: (f64, f64),
    near_sides: usize,
    at: Vec3,
  ) {
    if !self.shows(size.0) {
      // Thinner than can be told at this level: a plain bar of its mean thickness.
      let mean = marks.iter().map(|mark| mark.0).sum::<f64>() / real(marks.len().max(1));

      self.turned(
        paint,
        &[(mean * size.0, 0.0), (mean * size.0, size.1)],
        near_sides,
        at,
      );

      return;
    }

    let scaled: Vec<(f64, f64)> = marks
      .iter()
      .map(|&(out, up)| (out * size.0, up * size.1))
      .collect();
    // A smooth curve swings a little past its marks; hold it inside the size given.
    let outline: Vec<(f64, f64)> = smoothed(&scaled, self.detail.bands(CURVE_STEPS))
      .into_iter()
      .map(|(out, up)| (out.min(size.0), up.clamp(0.0, size.1)))
      .collect();
    let shape = lathe(&outline, self.round_sides(near_sides, size.0)).moved(at);
    let paint = self.grained(paint, Vec3::Y);

    self.solid(shape, &paint, Shading::Soft);
  }

  /// Adds a rounded body drawn through `rings`, lit as one soft form: a cushion, a
  /// limb, a sack. It is given as many sides as anything round its widest
  /// ([`Kit::round_sides`]), so a broad one is never a hexagon that covers a sixth less.
  pub(super) fn body(&mut self, paint: &Paint, rings: &[Ring], near_sides: usize) {
    let widest = rings.iter().fold(0.0, |most: f64, ring| {
      most.max(ring.across.length()).max(ring.up.length())
    });
    let shape = loft(rings, self.round_sides(near_sides, widest));

    self.solid(shape, paint, Shading::Round);
  }

  /// Adds a round bar from `from` to `to`, `radius` metres thick, that keeps its outline
  /// at every level: a rail, a rung, a handle.
  pub(super) fn bar(
    &mut self,
    paint: &Paint,
    from: Vec3,
    to: Vec3,
    radius: f64,
    near_sides: usize,
  ) {
    let sides = self.fair_sides(near_sides);
    let shape = crate::shape::tube(&[(from, radius), (to, radius)], sides);
    let paint = self.grained(paint, to - from);

    self.solid(shape, &paint, Shading::Soft);
  }
}
