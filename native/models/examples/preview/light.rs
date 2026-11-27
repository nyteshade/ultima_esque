//! How a taken picture is lit: sun with shadows, sky, the scene's own lamps, and the
//! darkening of corners the sky cannot reach.

use std::f64::consts::TAU;

use models::Vec3;

use crate::number::to_f64;
use crate::picture::{Picture, Seen};
use crate::scene::{Kind, Lamp, Scene};
use crate::shadow_map::ShadowMap;

/// Colour and strength of direct sunlight: a little warm, as sun on a clear day is
/// against the blue of the sky.
const SUN_LIGHT: [f64; 3] = [1.0, 0.95, 0.86];

/// Colour and strength of the light of the whole sky on a surface that faces straight
/// up: about a third of the sun's, bluish. A clear sky gives a fifth to a third of the
/// light on open ground.
const SKY_LIGHT: [f64; 3] = [0.30, 0.34, 0.42];

/// Colour and strength of the light thrown back up by the ground onto a surface that
/// faces straight down: a tenth of the sun's, in the ground's own green-brown.
const GROUND_LIGHT: [f64; 3] = [0.10, 0.10, 0.07];

/// The share of the sunlight on a leaf's far side that comes through it: leaves pass
/// about a third of the light that falls on them, tinted their own colour.
const THROUGH_LEAF: f64 = 0.35;

/// Colour of the ground: dull grass in linear light, dark enough that pale stone and
/// plaster stand off it.
const GROUND_COLOR: [f64; 3] = [0.17, 0.21, 0.10];

/// Side of the squares the ground is chequered in, in metres: one, so a picture can be
/// measured by counting them.
const GROUND_SQUARE: f64 = 1.0;

/// How much lighter every other square of the ground is, as a share: enough to count
/// by, not enough to distract.
const GROUND_CHEQUER: f64 = 0.06;

/// How many squares make one of the larger, more strongly marked squares: ten, a map
/// tile.
const GROUND_TILE_SQUARES: f64 = 10.0;

/// How much lighter every other tile-sized square is, as a share.
const GROUND_TILE_CHEQUER: f64 = 0.08;

/// Colour of a solid's inside where the cut lays it open.
const SECTION_COLOR: [f64; 3] = [0.03, 0.03, 0.035];

/// Colour of the sky at the horizon and straight overhead, in linear light.
const SKY_COLORS: ([f64; 3], [f64; 3]) = ([0.62, 0.70, 0.80], [0.24, 0.40, 0.68]);

/// Colour behind a model in a flat picture: a light grey-blue against which both pale
/// stone and dark timber show.
const BACKDROP: [f64; 3] = [0.58, 0.62, 0.68];

/// How many points round a surface are tried to see how much sky it is open to.
const OPENNESS_TRIES: usize = 14;

/// How far those points reach from the surface, as a share of the model's largest
/// measure, and the least and most that may be, in metres: corners the size of a
/// hand's breadth on a small thing, of a doorway on a town.
const OPENNESS_REACH: (f64, f64, f64) = (0.03, 0.08, 0.9);

/// How much of the sky's light a wholly closed-in corner still gets: light finds its
/// way into any corner by bouncing.
const DARKEST_CORNER: f64 = 0.25;

/// The golden angle, in radians: successive points turned by it never line up.
const GOLDEN_ANGLE: f64 = 2.399_963_229_728_653;

/// The three constants of interleaved gradient noise (Jimenez, "Next Generation Post
/// Processing in Call of Duty: Advanced Warfare", 2014): a value per pixel that differs
/// from every neighbour's, used to turn each pixel's tries differently.
const PIXEL_NOISE: (f64, f64, f64) = (0.067_110_56, 0.005_837_15, 52.982_918_9);

/// How strongly a lamp of power 1 lights a surface one metre away that faces it, as a
/// share of full sun. The browser version's hearth (power 13) then lights a wall 4 m
/// off at about a third of sunlight, a warm room; a candle (1.6) lights its table.
const LAMP_GAIN: f64 = 0.4;

/// The strength of a light carried at the camera in a picture taken standing, as a
/// share of full sun: enough to read a room that the sun does not enter, as eyes
/// adapted to indoors do.
const EYE_LIGHT: f64 = 0.22;

/// The light a scene is lit by.
pub(crate) struct Light {
  /// The direction toward the sun.
  toward_sun: Vec3,
  /// What the sun can see.
  shadows: ShadowMap,
  /// The scene's lamps.
  lamps: Vec<Lamp>,
  /// How far to look round a surface for what closes it in, in metres.
  reach: f64,
}

impl Light {
  /// The light on `scene` with the sun in the direction `toward_sun`, with everything
  /// above `cut` left out.
  pub(crate) fn on(scene: &Scene, toward_sun: Vec3, cut: f64) -> Self {
    let size = scene.bounds.size();
    let largest = size[0].max(size[1]).max(size[2]);

    Self {
      toward_sun,
      shadows: ShadowMap::cast(scene, toward_sun, cut),
      lamps: scene.lamps.clone(),
      reach: (largest * OPENNESS_REACH.0).clamp(OPENNESS_REACH.1, OPENNESS_REACH.2),
    }
  }

  /// The share of the sky a pixel's surface is open to, [`DARKEST_CORNER`] to 1: points
  /// are tried in the half-space the surface faces, and each that lies behind what the
  /// picture shows there counts as closed.
  fn openness(&self, picture: &Picture, at: usize, seen: &Seen) -> f64 {
    let (column, row) = (at % picture.camera.width, at / picture.camera.width);
    let noise = (PIXEL_NOISE.2
      * (PIXEL_NOISE.0 * to_f64(column) + PIXEL_NOISE.1 * to_f64(row)).fract())
    .fract();
    let across = seen.normal.any_square();
    let along = seen.normal.cross(across);
    let mut closed = 0.0;

    for try_at in 0..OPENNESS_TRIES {
      let share = (to_f64(try_at) + 0.5) / to_f64(OPENNESS_TRIES);
      let turn = to_f64(try_at) * GOLDEN_ANGLE + noise * TAU;
      let (out, round) = (share.sqrt(), (1.0 - share).sqrt());
      let offset = across * (round * turn.cos()) + along * (round * turn.sin()) + seen.normal * out;
      let tried = seen.point + offset * (self.reach * (0.25 + 0.75 * share));
      let Some((there, depth)) = picture.camera.spot(tried) else {
        continue;
      };
      let shown = picture.depth[there];

      if shown < depth - self.reach * 0.05 && depth - shown < self.reach * 2.0 {
        closed += 1.0;
      }
    }

    1.0 - (1.0 - DARKEST_CORNER) * closed / to_f64(OPENNESS_TRIES)
  }

  /// The colour of one pixel of `picture`, in linear light.
  pub(crate) fn color(&self, picture: &Picture, at: usize) -> [f64; 3] {
    let camera = &picture.camera;
    let Some(seen) = picture.seen[at] else {
      if !camera.is_deep() {
        return BACKDROP;
      }

      let rise = camera
        .ray(at % camera.width, at / camera.width)
        .y
        .clamp(0.0, 1.0)
        .sqrt();

      return [0, 1, 2].map(|channel| {
        SKY_COLORS.0[channel] + (SKY_COLORS.1[channel] - SKY_COLORS.0[channel]) * rise
      });
    };
    let own = match seen.kind {
      Kind::Glow => return seen.color,
      Kind::Section => return SECTION_COLOR,
      Kind::Ground => {
        let odd = |side: f64| {
          ((seen.point.x / side).floor() + (seen.point.z / side).floor()).rem_euclid(2.0)
        };
        let tone = 1.0
          + GROUND_CHEQUER * (odd(GROUND_SQUARE) - 0.5)
          + GROUND_TILE_CHEQUER * (odd(GROUND_SQUARE * GROUND_TILE_SQUARES) - 0.5);

        GROUND_COLOR.map(|channel| channel * tone)
      }
      Kind::Lit | Kind::Leaf => seen.color,
    };
    let facing = seen.normal.dot(self.toward_sun);
    let direct = if seen.kind == Kind::Leaf && seen.from_behind {
      facing.max(0.0) + THROUGH_LEAF * (-facing).max(0.0)
    } else if seen.kind == Kind::Leaf {
      facing.max(0.0) + THROUGH_LEAF * (-facing).max(0.0) * 0.5
    } else {
      facing.max(0.0)
    };
    let sun = if direct > 0.0 {
      direct * self.shadows.sun_share(seen.point, seen.normal)
    } else {
      0.0
    };
    let open = self.openness(picture, at, &seen);
    let (up, down) = (0.5 + 0.5 * seen.normal.y, 0.5 - 0.5 * seen.normal.y);
    let eye = if camera.is_deep() {
      EYE_LIGHT * seen.normal.dot(camera.toward(seen.point)).max(0.0)
    } else {
      0.0
    };
    let mut light = [0, 1, 2].map(|channel| {
      SUN_LIGHT[channel] * sun
        + (SKY_LIGHT[channel] * up + GROUND_LIGHT[channel] * down + eye) * open
    });

    for lamp in &self.lamps {
      let to_lamp = lamp.at - seen.point;
      let distance = to_lamp.length();
      let reaching = LAMP_GAIN * seen.normal.dot(to_lamp.unit_or(Vec3::Y)).max(0.0)
        / (1.0 + distance * distance);

      for channel in 0..3 {
        light[channel] += lamp.light[channel] * reaching * open;
      }
    }

    [0, 1, 2].map(|channel| own[channel] * light[channel])
  }
}
