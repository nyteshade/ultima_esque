//! Soft shadow leaves no lines along the picture's rows or columns.

use crate::drawn::{brightness, drawn};

/// A row is compared with the rows this many above and below it: the lines were one or two
/// rows thick, so the row next to a line may be part of it and the second is not.
const APART: usize = 2;

/// A line is a row (or column) most of whose pixels are darker than both of the rows it is
/// compared with. On ground that only slopes and fades, about a quarter of a row's pixels
/// are darker than both by the grain alone; the lines that were there darkened 60 to 94 in
/// a hundred, and after the cure the most in any row is 37 and in any column 20.
const MOST_DARKER_SHARE: f64 = 0.5;

/// The share of the entries of `line` that are darker than the same entry of both `before`
/// and `after`.
fn darker_share(line: &[u32], before: &[u32], after: &[u32]) -> f64 {
  let darker = line
    .iter()
    .zip(before)
    .zip(after)
    .filter(|((here, before), after)| here < before && here < after)
    .count();

  f64::from(u32::try_from(darker).unwrap()) / f64::from(u32::try_from(line.len()).unwrap())
}

/// The rows of `grid` that stand out as lines, each with the share of it that is darker.
fn lines_in(grid: &[Vec<u32>]) -> Vec<(usize, f64)> {
  (APART..grid.len() - APART)
    .map(|row| {
      (
        row,
        darker_share(&grid[row], &grid[row - APART], &grid[row + APART]),
      )
    })
    .filter(|(_row, share)| *share > MOST_DARKER_SHARE)
    .collect()
}

#[test]
fn near_flat_ground_shows_no_darker_rows_or_columns() {
  // Behind the avatar at noon: near ground that is nearly flat fills the lower half of the
  // picture, which is where the lines were (rows 716 to 1060 of this very view).
  let Some(picture) = drawn(&["--view", "third", "--hour", "12"]) else {
    return;
  };
  let rows = brightness(&picture);
  let columns: Vec<Vec<u32>> = (0..rows[0].len())
    .map(|across| rows.iter().map(|row| row[across]).collect())
    .collect();

  assert_eq!(
    (rows.len(), columns.len()),
    (1080, 1920),
    "rows and columns measured"
  );
  assert_eq!(lines_in(&rows), [], "rows darker than their neighbours");
  assert_eq!(
    lines_in(&columns),
    [],
    "columns darker than their neighbours"
  );
}
