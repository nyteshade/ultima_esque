//! Carpentry: sawn timbers and decks of boards.

use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::number::{real, whole};
use crate::shape::{Shape, Station, block, prism, scatter, sweep};

use super::chance::Chance;
use super::kit::Kit;

/// How far one board differs in brightness from the next, as a share: boards from
/// different trees and different years of weather.
const BOARD_TONE: f64 = 0.12;

/// Boards laid side by side: a deck, a cart's floor, a door, a fence of pales. In its own
/// space the boards run along z and are laid across x, their undersides on y = 0, the
/// whole centred over the origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Boards {
  /// Size across the boards (x), in metres.
  pub(crate) width: f64,
  /// Length of the boards (z), in metres.
  pub(crate) length: f64,
  /// Thickness of a board (y), in metres.
  pub(crate) thickness: f64,
  /// The most one board is wide, in metres; the width is shared out evenly.
  pub(crate) board: f64,
  /// The gap left between boards, in metres.
  pub(crate) gap: f64,
}

/// How nearly upright a beam must run, as the share of its length that is height, before
/// its cross-section is squared to the south instead of to the sky: past this the sky is
/// too close to the beam's own direction to square anything to.
const NEARLY_UPRIGHT: f64 = 0.9;

/// How far the corners of a sawn or riven timber are worn off, in metres: a centimetre,
/// the arris a plane or a few years of handling takes.
const ARRIS: f64 = 0.01;

/// The share of a timber's lesser half-side its worn corner must take for the corner
/// to be kept from farther off: a quarter, as in a rail or a frame under 8 cm.
const SLENDER: f64 = 0.25;

/// The most of a timber's lesser half-side its worn corner may take.
const ARRIS_SHARE: f64 = 0.4;

/// How far apart a cleft or adzed timber's faces change direction, in metres, up
/// close at stock quality: a stroke of the adze, or the run of the grain.
const ADZED: f64 = 0.25;

/// How far a timber's line is out of true at each such place, at most, in metres.
const WANY: f64 = 0.0025;

/// The paint of a part that runs along `direction`: with its grain set that way if it
/// is of a stuff that has one (timber, bark, thatch), and as it was if not (iron,
/// stone, cloth).
pub(crate) fn grained(paint: &Paint, direction: Vec3) -> Paint {
  if matches!(
    paint.surface,
    Surface::Wood | Surface::Bark | Surface::Thatch
  ) {
    paint.along(direction)
  } else {
    *paint
  }
}

impl Kit {
  /// Adds a straight timber from `from` to `to`, `width` across and `thickness` the
  /// other way (up, for a timber that lies; north–south, for one that stands).
  pub(crate) fn beam(&mut self, from: Vec3, to: Vec3, width: f64, thickness: f64, paint: &Paint) {
    let run = to - from;
    let upright = run.y.abs() > run.length() * NEARLY_UPRIGHT;
    let up = if upright { Vec3::Z } else { Vec3::Y };

    self.add(
      &self.bar(from, to, (width, thickness), up),
      &grained(paint, run),
      Shading::Flat,
    );
  }

  /// A timber from `from` to `to` as a bare shape: `section.0` across and `section.1`
  /// along `up`. Up close its corners are worn off and it is cut along its length
  /// (more finely as the quality rises) and each cut set a few millimetres out of
  /// true, as cleft and adzed timber is; from farther off it is a plain bar.
  pub(crate) fn bar(&self, from: Vec3, to: Vec3, section: (f64, f64), up: Vec3) -> Shape {
    let (w, t) = (section.0 / 2.0, section.1 / 2.0);
    let worn = ARRIS.min(w.min(t) * ARRIS_SHARE);

    // From farther off a timber is a plain bar, unless it is so slender that its worn
    // corners are much of its faces: those still turn its edges from the light as
    // they do up close. On the horizon, where only its colour is seen, it is plain.
    if !self.is_near() && (worn < w.min(t) * SLENDER || self.is_horizon()) {
      return prism(&[(-w, -t), (w, -t), (w, t), (-w, t)], from, to, up);
    }

    let outline = [
      (-w + worn, -t),
      (w - worn, -t),
      (w, -t + worn),
      (w, t - worn),
      (w - worn, t),
      (-w + worn, t),
      (-w, t - worn),
      (-w, -t + worn),
    ];
    if !self.is_near() {
      return prism(&outline, from, to, up);
    }

    let pieces = crate::number::whole((to - from).length() / self.grain(ADZED)).max(1);
    let stations: Vec<Station> = (0..=pieces)
      .map(|piece| {
        let at = from.lerp(to, crate::number::real(piece) / crate::number::real(pieces));
        let out = if piece == 0 || piece == pieces {
          Vec3::ZERO
        } else {
          Vec3::new(scatter(at, 1), scatter(at, 2), scatter(at, 3)) * WANY
        };

        Station {
          at: at + out,
          scale: 1.0,
        }
      })
      .collect();

    sweep(&outline, &stations, up, false)
  }

  /// Adds a sawn timber `size` (x, y, z) with the middle of its underside at the
  /// placement's origin; its corners are worn off up close.
  pub(crate) fn timber(&mut self, size: [f64; 3], frame: &Frame, paint: &Paint) {
    // The timber's length is its longest side; the bar is carried along it.
    let longest = (0..3).fold(
      0,
      |best, axis| if size[axis] > size[best] { axis } else { best },
    );
    let (side, up) = ((longest + 1) % 3, (longest + 2) % 3);
    let axis = |which: usize| [Vec3::X, Vec3::Y, Vec3::Z][which];
    let middle = Vec3::Y * (size[1] / 2.0);
    let half = axis(longest) * (size[longest] / 2.0);
    let shape = self.bar(
      middle - half,
      middle + half,
      (size[side], size[up]),
      axis(up),
    );

    self.place(shape, frame, &grained(paint, axis(longest)), Shading::Flat);
  }

  /// Adds a sawn timber standing square to the axes with the middle of its underside at
  /// `base`.
  pub(crate) fn timber_at(&mut self, size: [f64; 3], base: Vec3, paint: &Paint) {
    self.timber(size, &Frame::at(base), paint);
  }

  /// Adds boards laid side by side, placed by `frame`: each its own board with its own
  /// weathering where the gaps between them show, and one slab from farther off.
  pub(crate) fn boards(&mut self, boards: &Boards, frame: &Frame, paint: &Paint, seed: u32) {
    if !self.shows(boards.gap) || !self.is_close() {
      self.place(
        block(boards.width, boards.thickness, boards.length),
        frame,
        &grained(paint, Vec3::Z),
        Shading::Flat,
      );

      return;
    }

    let count = whole((boards.width / boards.board).ceil()).max(1);
    let pitch = boards.width / real(count);
    let mut chance = Chance::new(
      seed,
      whole(boards.width * boards.length).try_into().unwrap_or(0),
    );

    for at in 0..count {
      let middle = (real(at) + 0.5) * pitch - boards.width / 2.0;
      let own = Frame::at(Vec3::X * middle).then(frame);

      self.timber(
        [pitch - boards.gap, boards.thickness, boards.length],
        &own,
        &paint.toned(chance.tone(BOARD_TONE)),
      );
    }
  }
}
