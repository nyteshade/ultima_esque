//! Worn ground: the earth and cobbles of a yard that is walked on all day.

use crate::number::{real, whole};
use crate::yard::YardItem;

use super::outline::Outline;
use super::patch::Patch;
use super::site::{SitePart, SiteThing};
use super::site_builder::{OFF_STREET, SiteBuilder};

/// What worn ground is worn to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Worn {
  /// Bare beaten earth, in pieces with a worn edge: a path's.
  Earth,
  /// Gravel or cobbles of a colour, laid as paving is.
  Laid([u8; 3]),
}

/// How far one piece of worn earth is lapped over the next of its run, in metres:
/// the piece's rounded end, which draws in by about a square's half.
const LAP: f64 = 1.5;

/// The longest piece worn earth is laid in, in metres: each piece is stood on real
/// ground by itself, and one longer than this would not lie on a slope.
const PIECE: f64 = 10.0;

/// Side of the squares worn ground is tried in, in metres: the ground's own grid, so
/// a square lies on ground that is nearly flat under it. Same value as `SLAB` in the
/// game's `site_fitter/paving.rs`.
const SQUARE: f64 = 2.5;

impl SiteBuilder {
  /// True when a square of worn ground may lie somewhere: the game refuses a building
  /// whose walls come within [`OFF_STREET`] of any paving, so none is laid there.
  fn may_be_worn(&self, square: &Patch) -> bool {
    let near = Outline::Rect(square.grown(OFF_STREET));

    self
      .footings
      .iter()
      .all(|(other, _)| near.apart(other) >= 0.0)
      && !self.walls.iter().any(|wall| square.overlaps(wall, 0.0))
  }

  /// Wears a rectangle of ground wherever no building stands within [`OFF_STREET`],
  /// in strips a square deep: to bare earth, in pieces with a worn edge, or to gravel
  /// laid as paving. Unlike a street, worn ground is stood on by whatever a yard
  /// holds; a building raised later keeps off it as it does off a street.
  pub(super) fn tread(&mut self, ground: &Patch, worn: Worn) {
    // The strips run the long way of the ground: `along` it and `across` it stand for
    // x and z, or for z and x where it is deeper than it is wide.
    let turned = ground.depth() > ground.width();
    let corner = |along: f64, across: f64| {
      if turned {
        (across, along)
      } else {
        (along, across)
      }
    };
    let (start, length, side, breadth) = if turned {
      (ground.north, ground.depth(), ground.west, ground.width())
    } else {
      (ground.west, ground.width(), ground.north, ground.depth())
    };
    let (squares, rows) = (
      whole((length / SQUARE).round()).max(1),
      whole((breadth / SQUARE).round()).max(1),
    );
    let (step, deep) = (length / real(squares), breadth / real(rows));

    for row in 0..rows {
      let near = side + real(row) * deep;
      let mut from: Option<f64> = None;

      for square in 0..=squares {
        let at = start + real(square) * step;
        let clear = square < squares
          && self.may_be_worn(&Patch::between(
            corner(at, near),
            corner(at + step, near + deep),
          ));
        let too_long = from.is_some_and(|from| worn == Worn::Earth && at - from >= PIECE);

        if let Some(begun) = from.filter(|_| !clear || too_long) {
          // A piece of earth has a worn, rounded edge: where a run goes on in another
          // piece the two are lapped, so no grass shows between them.
          let lap = if too_long && clear { LAP } else { 0.0 };
          let strip = Patch::between(corner(begun, near), corner(at, near + deep));
          let piece = Patch::between(corner(begun, near), corner(at + lap, near + deep));
          let (x, z) = piece.middle();
          let thing = match worn {
            Worn::Earth => YardItem::TroddenEarth {
              width: piece.width(),
              depth: piece.depth(),
            },
            Worn::Laid(color) => YardItem::Paving {
              width: strip.width(),
              depth: strip.depth(),
              color,
            },
          };

          self.worn.push(strip);
          self.site.parts.push(SitePart {
            thing: SiteThing::Yard(thing),
            x,
            z,
            turn: 0.0,
          });
          from = None;
        }

        if clear && from.is_none() {
          from = Some(at);
        }
      }
    }
  }
}
