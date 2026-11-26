//! The herds in the squares round the avatar.

use world::js_number::{max, round};
use world::{Manifest, WorldSampler};

use super::herd::{Herd, settle_herd};
use super::herd_squares::herd_squares;
use crate::rules_error::RulesError;

/// The largest number up to which every whole number is a number of its own: 2 to the
/// power 53. Squares numbered further out than this are not counted one by one. Same
/// value as `COUNTED_BY_ONES` in herd-range.js.
const COUNTED_BY_ONES: f64 = 9_007_199_254_740_992.0;

/// Herds this many squares off or less are kept. Same value as `KEPT` in herd-range.js.
const KEPT: f64 = 2.0;

/// How far off the squares whose herds are alive lie: one square each way, counted by
/// how far off each is. Same squares as `-ALIVE` to `ALIVE` in herd-range.js.
const ALIVE: [f64; 3] = [-1.0, 0.0, 1.0];

/// One square of the map that is kept, and the herd that lives there.
#[derive(Debug, Clone, PartialEq)]
struct Square {
  /// The square's column. Not wrapped.
  sx: f64,
  /// The square's row. Not wrapped.
  sy: f64,
  /// Its herd, if one lives there.
  herd: Option<Herd>,
}

/// The herds that graze the open country: `createHerdRange` in herd-range.js.
///
/// The map is divided into squares, and a square whose middle is the right kind of
/// ground has a herd living there. Only the herds in the squares around the avatar exist
/// at any time.
#[derive(Debug, Clone)]
pub struct HerdRange<'world> {
  /// The world manifest.
  manifest: &'world Manifest,
  /// World lookups.
  sampler: &'world WorldSampler<'world>,
  /// The squares kept, in the order [`HerdRange::squares`] gives them.
  squares: Vec<Square>,
}

impl<'world> HerdRange<'world> {
  /// No herds yet, over the world `manifest` describes.
  #[must_use]
  pub fn new(manifest: &'world Manifest, sampler: &'world WorldSampler<'world>) -> Self {
    Self {
      manifest,
      sampler,
      squares: Vec::new(),
    }
  }

  /// The squares kept: each square's column and row, not wrapped, and its herd, if one
  /// lives there. Those that stayed near come first, oldest first, then those brought
  /// along when the position was given a whole map from where it last was, then those
  /// newly settled.
  pub fn squares(&self) -> impl Iterator<Item = (f64, f64, Option<&Herd>)> {
    self
      .squares
      .iter()
      .map(|square| (square.sx, square.sy, square.herd.as_ref()))
  }

  /// Moves the herds on by a frame of `dt` seconds, taken as `frame_length` has it: drops
  /// those left far behind, settles those of squares come near, and moves every animal of
  /// the squares round the avatar. `avatar` is the avatar's position in tiles, wrapped or
  /// not: a herd is kept, each animal as it was, when the position is given a whole map
  /// from where it last was. `day` is how much daylight there is, 0–1; `random` is a
  /// source of numbers from 0 up to but not 1.
  ///
  /// # Errors
  ///
  /// What [`settle_herd`] refuses: a position that is not a finite number has no square
  /// to settle, and the JavaScript throws a `RangeError` with the same words.
  pub fn step(
    &mut self,
    dt: f64,
    [x, y]: [f64; 2],
    day: f64,
    random: &mut impl FnMut() -> f64,
  ) -> Result<(), RulesError> {
    let tile = self.manifest.tile_size_meters;
    let squares = herd_squares(self.manifest);
    let here = [(x / squares.width).floor(), (y / squares.height).floor()];

    // A place that is not a finite number has no square. Settling it refuses, in the one
    // set of words, before any herd that is kept is touched.
    if !here[0].is_finite() || !here[1].is_finite() {
      settle_herd(self.manifest, self.sampler, here[0], here[1])?;
    }

    let far = |sx: f64, sy: f64| (sx - here[0]).abs() > KEPT || (sy - here[1]).abs() > KEPT;
    let (mut kept, left): (Vec<Square>, Vec<Square>) = std::mem::take(&mut self.squares)
      .into_iter()
      .partition(|square| !far(square.sx, square.sy));

    // The avatar may be given a whole map from where it last was: the same place. A
    // square left far behind is then looked for that many maps on, and if it is near
    // there its herd comes along, each animal as it was, rather than being forgotten
    // and settled afresh. On a map of few squares the place may be taken already.
    for mut square in left {
      let east = round((here[0] - square.sx) / squares.across) * squares.across;
      let south = round((here[1] - square.sy) / squares.down) * squares.down;
      // Squares numbered past what a number counts by ones cannot be told a map apart.
      let counted = max(
        max(square.sx.abs(), square.sy.abs()),
        max(east.abs(), south.abs()),
      ) <= COUNTED_BY_ONES;
      let (sx, sy) = (square.sx + east, square.sy + south);

      if !counted || far(sx, sy) || kept.iter().any(|other| other.sx == sx && other.sy == sy) {
        continue;
      }

      for animal in square.herd.iter_mut().flat_map(|herd| &mut herd.animals) {
        animal.carry(east * squares.width * tile, south * squares.height * tile);
      }

      kept.push(Square { sx, sy, ..square });
    }

    self.squares = kept;

    // Counted by how far off each square is, not by its own number: a square so far out
    // that adding one to its number leaves it unchanged would never be passed.
    for down in ALIVE {
      for across in ALIVE {
        let (sx, sy) = (here[0] + across, here[1] + down);
        let found = self
          .squares
          .iter()
          .position(|square| square.sx == sx && square.sy == sy);
        let at = if let Some(at) = found {
          at
        } else {
          let herd = settle_herd(self.manifest, self.sampler, sx, sy)?;

          self.squares.push(Square { sx, sy, herd });
          self.squares.len() - 1
        };

        for animal in self
          .squares
          .get_mut(at)
          .and_then(|square| square.herd.as_mut())
          .map_or(&mut [][..], |herd| &mut herd.animals[..])
        {
          animal.step(
            dt,
            [x * tile, y * tile],
            day,
            self.sampler,
            self.manifest,
            random,
          );
        }
      }
    }

    Ok(())
  }
}
