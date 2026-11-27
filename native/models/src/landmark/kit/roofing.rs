//! Roofing: a pitch covered with cleft shingles (or small tiles), row over row.

use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading};
use crate::number::{nearest, real, whole};
use crate::shape::block;

use super::chance::Chance;
use super::hewn::hewn_cells;
use super::kit::Kit;
use super::timber::grained;

/// How far one shingle differs in brightness from the next, as a share.
const SHINGLE_TONE: f64 = 0.16;

/// Width of the gap between two shingles of a row, in metres.
const SHINGLE_GAP: f64 = 0.006;

/// How much of a shingle's length is covered by the row above, as a share: a shingle
/// roof is laid to show a little under half of each.
const LAP: f64 = 0.55;

/// How many strips a shingle's face is cut into along its grain at stock quality:
/// one, a flat face; the split grain shows from double quality.
const CLEFT: f64 = 1.0;

/// One pitch of a small roof, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pitch {
  /// Its length along the ridge.
  pub(crate) along: f64,
  /// Its length down the slope, from the ridge to the eaves.
  pub(crate) slope: f64,
  /// How steep it is, in radians from level.
  pub(crate) steep: f64,
  /// One shingle: its width, its length and its thickness.
  pub(crate) shingle: (f64, f64, f64),
}

impl Pitch {
  /// The placement of a pitch whose ridge runs along x through `ridge` (the middle of
  /// the ridge line) and which falls toward `side` (1 for south, -1 for north).
  pub(crate) fn falling(&self, ridge: Vec3, side: f64) -> Frame {
    let down = Vec3::new(0.0, -self.steep.sin(), side * self.steep.cos());
    let along = Vec3::X * side;

    Frame {
      x: along,
      y: down.cross(along),
      z: down,
      origin: ridge,
    }
  }
}

impl Kit {
  /// Adds one pitch of a roof, placed by `frame` (its x along the ridge, its z down
  /// the slope from the ridge at the origin, its y out of the roof): boards covered
  /// with rows of shingles up close, one slab from farther off.
  pub(crate) fn shingled(&mut self, pitch: &Pitch, frame: &Frame, paint: &Paint, seed: u32) {
    // On the coarser rung the shingles are drawn larger, so that there are half as many.
    let larger = self.coarser().sqrt();
    let (wide, long, thick) = (
      pitch.shingle.0 * larger,
      pitch.shingle.1 * larger,
      pitch.shingle.2,
    );
    let slab =
      |height: f64| block(pitch.along, height, pitch.slope).moved(Vec3::Z * (pitch.slope / 2.0));

    if !self.is_near() {
      self.place(slab(thick * 3.0), frame, paint, Shading::Flat);

      return;
    }

    self.place(
      slab(thick),
      frame,
      &paint.toned(1.0 - SHINGLE_TONE * 2.0),
      Shading::Flat,
    );

    let gauge = long * (1.0 - LAP);
    let rows = whole((pitch.slope / gauge).ceil()).max(1);
    let gauge = pitch.slope / real(rows);
    // At a lower quality the shingles are drawn wider, and so fewer; at a higher one
    // each is cut along its grain.
    let quality = self.detail().quality;
    let across = whole((pitch.along / (wide / quality.min(1.0).sqrt())).ceil()).max(1);
    let cleft = nearest(quality.max(1.0) * CLEFT).max(1);
    let wide = pitch.along / real(across);
    let tilt = (thick / gauge).clamp(-1.0, 1.0).asin();
    let mut chance = Chance::new(seed, 3);

    for row in 0..rows {
      // Alternate rows start half a shingle along, to cover the gaps below.
      let shift = if row % 2 == 1 { wide / 2.0 } else { 0.0 };
      let length = long.min(gauge * real(row + 1));

      for at in 0..=across {
        let (from, to) = (
          (real(at) * wide - shift).max(0.0),
          (real(at + 1) * wide - shift).min(pitch.along),
        );

        if to - from < SHINGLE_GAP * 2.0 {
          continue;
        }

        let own = Frame::IDENTITY
          .moved(Vec3::Z * (-length / 2.0))
          .turned_about(Vec3::X, -tilt)
          .moved(Vec3::new(
            (from + to) / 2.0 - pitch.along / 2.0,
            thick,
            gauge * real(row + 1),
          ))
          .then(frame);

        self.place(
          hewn_cells(
            [to - from - SHINGLE_GAP, thick, length],
            [cleft, 1, 1],
            thick / 4.0,
            seed,
          ),
          &own,
          &grained(&paint.toned(chance.tone(SHINGLE_TONE)), Vec3::Z),
          Shading::Flat,
        );
      }
    }
  }
}
