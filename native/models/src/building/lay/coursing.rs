//! Setting pieces out in courses on a sheet: the stones of a wall, the boards of a floor.

use super::blocked::Blocked;
use super::laid::Laid;
use super::vary::{between, vary};

/// The smallest piece worth laying, in metres either way: a sliver under 3 cm is left to
/// the mortar, as a mason leaves it.
const LEAST_PIECE: f64 = 0.03;

/// The place in a course the course's own height is drawn from, so that it does not
/// follow the first piece's length. Any number no course reaches serves.
const HEIGHT_PLACE: usize = 1_000_003;

/// The share of the shortest piece below which what is left of a run joins the piece
/// before it instead of becoming a piece of its own: half, so no closer is under half
/// the least length.
const CLOSER_SHARE: f64 = 0.5;

/// How pieces are set out on a sheet: in courses of varying height, each piece of its
/// own length, round whatever is blocked. Every course runs the whole sheet at one
/// height, as coursed masonry and floorboards do, so the courses of two sheets set out
/// with the same seed and rise line up where the sheets meet.
pub(in super::super) struct Coursing<'a> {
  /// The lowest and highest edges of the sheet, in metres up it.
  pub(in super::super) rise: (f64, f64),
  /// The least and greatest height of a course, in metres.
  pub(in super::super) heights: (f64, f64),
  /// The least and greatest length of a piece, in metres.
  pub(in super::super) lengths: (f64, f64),
  /// What the heights of the courses are drawn from: two sheets given the same seed
  /// and rise have their courses at the same heights.
  pub(in super::super) seed: u32,
  /// What the lengths of the pieces are drawn from.
  pub(in super::super) pieces_seed: u32,
  /// What is left bare.
  pub(in super::super) blocked: &'a [Blocked],
  /// The start and end of the sheet along itself for a course between two heights: a
  /// gable narrows upward, a round floor is widest across its middle.
  pub(in super::super) run: &'a dyn Fn(f64, f64) -> (f64, f64),
}

impl Coursing<'_> {
  /// Every piece, course by course from the lowest.
  pub(in super::super) fn lay(&self) -> Vec<Laid> {
    let mut laid = Vec::new();
    let (mut low, mut course) = (self.rise.0, 0);

    while low < self.rise.1 - LEAST_PIECE {
      let mut high = low + between(self.heights, vary(self.seed, course, HEIGHT_PLACE));

      // What would be left over the last course joins it when it is under half a course.
      if self.rise.1 - high < self.heights.0 * CLOSER_SHARE {
        high = self.rise.1;
      }

      self.course(course, low, high, &mut laid);
      low = high;
      course += 1;
    }

    laid
  }

  /// Lays one course between two heights.
  fn course(&self, course: usize, low: f64, high: f64, laid: &mut Vec<Laid>) {
    let (from, to) = (self.run)(low, high);
    let crossing = |rect: &&Blocked| rect.low < high && rect.high > low;
    let mut breaks = vec![from, to];
    let mut place = 0;

    for rect in self.blocked.iter().filter(crossing) {
      breaks.extend([rect.from, rect.to].map(|edge| edge.clamp(from, to)));
    }

    breaks.sort_by(f64::total_cmp);

    for pair in breaks.windows(2) {
      let (start, end) = (pair[0], pair[1]);

      if end - start < LEAST_PIECE {
        continue;
      }

      let middle = (start + end) / 2.0;
      let mut free = vec![(low, high)];

      for rect in self.blocked.iter().filter(crossing) {
        if rect.from < middle && rect.to > middle {
          free = free
            .into_iter()
            .flat_map(|(a, b)| [(a, b.min(rect.low)), (a.max(rect.high), b)])
            .filter(|(a, b)| b - a >= LEAST_PIECE)
            .collect();
        }
      }

      for (bottom, top) in free {
        let mut at = start;

        while at < end - LEAST_PIECE {
          let mut next = at + between(self.lengths, vary(self.pieces_seed, course, place));

          if end - next < self.lengths.0 * CLOSER_SHARE {
            next = end;
          }

          laid.push(Laid {
            from: at,
            to: next,
            low: bottom,
            high: top,
            course,
            place,
          });
          at = next;
          place += 1;
        }
      }
    }
  }
}
