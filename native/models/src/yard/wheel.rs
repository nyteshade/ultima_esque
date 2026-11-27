//! A wheelwright's wheel: nave, spokes, felloes and an iron tyre.

use std::f64::consts::TAU;

use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::number::real;
use crate::shape::{Station, cylinder, lathe, prism, sweep};

use crate::landmark::kit::Kit;
use crate::landmark::palette::IRON;

/// How many sides the round of a wheel has up close for each spoke: with twelve spokes
/// a cart wheel's rim is cut every 6°.
const SIDES_PER_SPOKE: usize = 5;

/// Sides of the disc that stands for a wheel on the horizon, where it is two pixels
/// across.
const HORIZON_SIDES: usize = 5;

/// How much narrower a spoke is at the felloe than at the nave, as a share: a spoke is
/// shaved down toward its tongue.
const SPOKE_TAPER: f64 = 0.75;

/// How much thicker the nave is at its middle than at its ends, as a share: it is
/// turned to a barrel so the spoke mortices have wood round them.
const NAVE_SWELL: f64 = 1.25;

/// Width of the open joint between two felloes, in metres.
const FELLOE_JOINT: f64 = 0.006;

/// How far one felloe differs in brightness from the next, as a share.
const FELLOE_TONE: f64 = 0.1;

/// A spoked wooden wheel, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Wheel {
  /// Radius over the tyre.
  pub(super) radius: f64,
  /// The nave: its radius at the ends and its length along the axle.
  pub(super) nave: (f64, f64),
  /// How many spokes; two to a felloe.
  pub(super) spokes: usize,
  /// A spoke's section at the nave: its width round the wheel and its thickness along
  /// the axle.
  pub(super) spoke: (f64, f64),
  /// A felloe's section: its depth toward the nave and its width along the axle.
  pub(super) felloe: (f64, f64),
  /// Thickness of the iron tyre.
  pub(super) tyre: f64,
}

impl Wheel {
  /// The placement that stands a wheel built lying flat on an axle along x, its middle
  /// at `middle`, its outer face toward `side` (1 for east, -1 for west).
  pub(super) fn on_axle(middle: Vec3, side: f64) -> Frame {
    Frame {
      x: Vec3::Y,
      y: Vec3::X * side,
      z: Vec3::Z * -side,
      origin: middle,
    }
  }

  /// Adds the wheel, lying flat about the origin of the kit's current space with its
  /// axle along y.
  pub(super) fn add(&self, kit: &mut Kit, wood: &Paint) {
    let iron = Paint::new(IRON, Surface::Metal);
    let sides = kit.sides(self.spokes * SIDES_PER_SPOKE).max(self.spokes);
    let (half, nave_half) = (self.felloe.1 / 2.0, self.nave.1 / 2.0);
    let wooden = self.radius - self.tyre;
    let inner = wooden - self.felloe.0;

    if kit.is_horizon() {
      kit.add_round(
        &cylinder(self.radius, self.felloe.1, HORIZON_SIDES).moved(Vec3::Y * -half),
        wood,
        Shading::Soft,
      );

      return;
    }

    // The tyre, shrunk on over the felloes.
    kit.add(
      &lathe(
        &[
          (self.radius, -half),
          (self.radius, half),
          (wooden, half),
          (wooden, -half),
          (self.radius, -half),
        ],
        sides,
      ),
      &iron,
      Shading::Soft,
    );

    let felloes = (self.spokes / 2).max(1);

    if kit.is_near() {
      let pieces = (sides / felloes).max(2);

      for felloe in 0..felloes {
        let from = TAU * real(felloe) / real(felloes) + FELLOE_JOINT / wooden;
        let sweep_angle = TAU / real(felloes) - 2.0 * FELLOE_JOINT / wooden;
        let middle_radius = (wooden + inner) / 2.0;
        let stations: Vec<Station> = (0..=pieces)
          .map(|piece| {
            let angle = from + sweep_angle * real(piece) / real(pieces);

            Station {
              at: Vec3::new(angle.cos(), 0.0, angle.sin()) * middle_radius,
              scale: 1.0,
            }
          })
          .collect();
        let (deep, wide) = (self.felloe.0 / 2.0, half * 0.94);
        let arc = sweep(
          &[(-deep, -wide), (deep, -wide), (deep, wide), (-deep, wide)],
          &stations,
          Vec3::Y,
          false,
        );
        let tone = if felloe % 2 == 0 {
          1.0 - FELLOE_TONE
        } else {
          1.0 + FELLOE_TONE
        };

        kit.add_round(&arc, &wood.toned(tone), Shading::Soft);
      }
    } else {
      kit.add_round(
        &lathe(
          &[
            (wooden, -half * 0.94),
            (wooden, half * 0.94),
            (inner, half * 0.94),
            (inner, -half * 0.94),
            (wooden, -half * 0.94),
          ],
          sides,
        ),
        wood,
        Shading::Soft,
      );
    }

    // The nave, turned to a barrel and bound with two iron bands.
    let nave_sides = kit.sides(self.spokes * 2);
    let swell = self.nave.0 * NAVE_SWELL;

    kit.add(
      &lathe(
        &[
          (self.nave.0 * 0.8, -nave_half),
          (self.nave.0, -nave_half * 0.85),
          (swell, -nave_half * 0.3),
          (swell, nave_half * 0.3),
          (self.nave.0, nave_half * 0.85),
          (self.nave.0 * 0.8, nave_half),
        ],
        nave_sides,
      ),
      // Turned from a length of elm, its grain along the axle.
      &wood.toned(1.0 - FELLOE_TONE).along(Vec3::Y),
      Shading::Soft,
    );

    if kit.is_near() {
      for end in [-1.0, 1.0] {
        let (low, high) = (nave_half * 0.62 * end, nave_half * 0.82 * end);
        let (low, high) = (low.min(high), low.max(high));
        let band = self.nave.0 * 1.12;

        kit.add(
          &lathe(&[(band, low), (band, high)], nave_sides),
          &iron,
          Shading::Soft,
        );
      }
    }

    let shown = if kit.is_close() { self.spokes } else { felloes };
    let (wide, thick) = (self.spoke.0 / 2.0, self.spoke.1 / 2.0);

    for spoke in 0..shown {
      let angle = TAU * (real(spoke) + 0.5) / real(shown);
      let out = Vec3::new(angle.cos(), 0.0, angle.sin());
      let stations = [
        Station {
          at: out * (swell * 0.9),
          scale: 1.0,
        },
        Station {
          at: out * (inner + self.felloe.0 * 0.2),
          scale: SPOKE_TAPER,
        },
      ];
      let section = [
        (-wide, -thick),
        (wide, -thick),
        (wide, thick),
        (-wide, thick),
      ];

      if kit.is_close() {
        kit.add(
          &sweep(&section, &stations, Vec3::Y, false),
          wood,
          Shading::Flat,
        );
      } else {
        kit.add(
          &prism(&section, stations[0].at, stations[1].at, Vec3::Y),
          wood,
          Shading::Flat,
        );
      }
    }
  }
}
