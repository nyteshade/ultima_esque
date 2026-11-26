//! A solid cut from a grid of cells: the way walls with doorways and windows are built.

use crate::number::real;

/// Two breakpoints closer than this are one: a tenth of a millimetre, in whatever unit
/// the axis is in. It keeps a cell from being too thin to have a face.
const SAME_BREAK: f64 = 1e-4;

/// A solid made of the filled cells of a grid whose lines need not be evenly spaced.
///
/// The grid has three axes, `u`, `v` and `w`; what they mean is up to whoever maps the
/// grid into space when the lattice is skinned (east, up and south for a house; angle,
/// height and radius for a round tower). Cells are filled and emptied by range, so a
/// doorway is one call that empties a box out of a wall, and every face that results
/// lies on a grid line: the skin has no gaps and no faces that only half meet.
#[derive(Debug, Clone, PartialEq)]
pub struct Lattice {
  /// Breakpoints along `u`, ascending.
  pub(super) us: Vec<f64>,
  /// Breakpoints along `v`, ascending.
  pub(super) vs: Vec<f64>,
  /// Breakpoints along `w`, ascending.
  pub(super) ws: Vec<f64>,
  /// When `u` is an angle that comes back to where it started, how far round a whole
  /// turn is; the last cell then runs from the last breakpoint on to the first.
  pub(super) turn: Option<f64>,
  /// One flag per cell, `u` fastest, then `v`, then `w`: true where solid.
  pub(super) solid: Vec<bool>,
}

impl Lattice {
  /// An empty lattice with the given breakpoints along each axis, in any order and with
  /// repeats: they are sorted and near-equal ones merged. Name every edge anything will
  /// be filled or emptied to, since a range can only follow grid lines.
  #[must_use]
  pub fn new(us: &[f64], vs: &[f64], ws: &[f64]) -> Self {
    Self::build(us, vs, ws, None)
  }

  /// An empty lattice whose `u` axis is an angle that wraps after `turn` (a full circle
  /// in radians): the wall of a round tower. Breakpoints along `u` must lie in
  /// `[0, turn)`.
  #[must_use]
  pub fn wrapping(us: &[f64], vs: &[f64], ws: &[f64], turn: f64) -> Self {
    Self::build(us, vs, ws, Some(turn))
  }

  /// Sorts and merges the breakpoints and makes every cell empty.
  fn build(us: &[f64], vs: &[f64], ws: &[f64], turn: Option<f64>) -> Self {
    let tidy = |values: &[f64]| {
      let mut sorted: Vec<f64> = values
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .collect();

      sorted.sort_by(f64::total_cmp);
      sorted.dedup_by(|later, earlier| *later - *earlier < SAME_BREAK);
      sorted
    };
    let mut lattice = Self {
      us: tidy(us),
      vs: tidy(vs),
      ws: tidy(ws),
      turn,
      solid: Vec::new(),
    };
    let [across, up, deep] = lattice.cells();

    lattice.solid = vec![false; across * up * deep];
    lattice
  }

  /// How many cells there are along each axis.
  #[must_use]
  pub fn cells(&self) -> [usize; 3] {
    let along_u = if self.turn.is_some() {
      self.us.len()
    } else {
      self.us.len().saturating_sub(1)
    };

    [
      along_u,
      self.vs.len().saturating_sub(1),
      self.ws.len().saturating_sub(1),
    ]
  }

  /// The middle of cell `at` along `u`.
  fn middle_u(&self, at: usize) -> f64 {
    let next = match (self.us.get(at + 1), self.turn) {
      (Some(&next), _) => next,
      (None, Some(turn)) => self.us[0] + turn,
      (None, None) => self.us[at],
    };

    (self.us[at] + next) / 2.0
  }

  /// Makes every cell whose middle lies inside the three ranges solid, or empty. Each
  /// range is (from, to). On a wrapping lattice a `u` range may run past either end of
  /// the turn (from -0.2 to 0.2 straddles the seam).
  pub fn set(&mut self, u: (f64, f64), v: (f64, f64), w: (f64, f64), solid: bool) {
    let [across, up, deep] = self.cells();
    let inside = |range: (f64, f64), value: f64| value > range.0 && value < range.1;
    let turn = self.turn.unwrap_or(0.0);

    for k in 0..deep {
      if !inside(w, (self.ws[k] + self.ws[k + 1]) / 2.0) {
        continue;
      }

      for j in 0..up {
        if !inside(v, (self.vs[j] + self.vs[j + 1]) / 2.0) {
          continue;
        }

        for i in 0..across {
          let middle = self.middle_u(i);

          if inside(u, middle) || inside(u, middle - turn) || inside(u, middle + turn) {
            self.solid[i + across * (j + up * k)] = solid;
          }
        }
      }
    }
  }

  /// Makes the cells inside the ranges solid.
  pub fn fill(&mut self, u: (f64, f64), v: (f64, f64), w: (f64, f64)) {
    self.set(u, v, w, true);
  }

  /// Empties the cells inside the ranges: cuts an opening.
  pub fn cut(&mut self, u: (f64, f64), v: (f64, f64), w: (f64, f64)) {
    self.set(u, v, w, false);
  }

  /// True when cell (`i`, `j`, `k`) is solid. A cell outside the grid is empty, except
  /// that `i` wraps on a wrapping lattice.
  pub(super) fn is_solid(&self, i: isize, j: isize, k: isize) -> bool {
    let [across, up, deep] = self.cells();
    let wrap = |at: isize, count: usize| {
      let count = isize::try_from(count).unwrap_or(isize::MAX);

      if self.turn.is_some() && count > 0 {
        at.rem_euclid(count)
      } else {
        at
      }
    };
    let (Ok(i), Ok(j), Ok(k)) = (
      usize::try_from(wrap(i, across)),
      usize::try_from(j),
      usize::try_from(k),
    ) else {
      return false;
    };

    i < across && j < up && k < deep && self.solid[i + across * (j + up * k)]
  }

  /// The share of the cells that are solid, 0–1: a quick way to see a plan was not left
  /// empty.
  #[must_use]
  pub fn filled_share(&self) -> f64 {
    if self.solid.is_empty() {
      return 0.0;
    }

    real(self.solid.iter().filter(|&&solid| solid).count()) / real(self.solid.len())
  }
}
