//! A cracked lump of basalt with fire in its cracks: `ember_rock_a`.

use std::collections::BTreeMap;

use rules::color::srgb_to_linear;

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::{nearest, place, real};
use crate::prop::{Prop, PropSize};
use crate::shape::Shape;

use super::dice::Dice;
use super::glow_band::part_face;
use super::parts::Parts;
use super::rock::grid;
use super::stone::{StoneLook, open_depth, stone, true_open_width};
use super::stone_paint::{MOTTLE, StoneTones, UNDERSIDE, paint_stone};

/// The size of the ember rock. Volcanic bombs and blocks thrown from a vent are
/// 0.3–2 m; 0.9 m at the catalog's 0.7–1.6 gives 0.63–1.44 m. (The browser version's
/// was 1.8 m across.)
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 0.9,
  real_range: (0.3, 2.0),
  catalog_scale: (0.7, 1.6),
};

/// Radius of what the game's collision takes the rock for, in metres at scale 1. Same
/// value as `ember_rock` in `GIRTH` in `renderer/prop-colliders.js`.
const GIRTH: f64 = 0.6;

/// The shape of the lump: a block of basalt, which breaks square along its cooling
/// joints into flat faces with sharp edges, built just outside the collision's circle
/// and cracked through where it is still hot inside. Up close it is cut on 98 squares
/// round, fine enough that a crack is cut at most 7% wider than it is and its narrow
/// open floor falls on the squares evenly whichever way it runs (on 88 the glow seen
/// from the east was a fifth more than from the south), while the crust and its hot
/// inside stay within a rock's budget.
const CRUST: StoneLook = StoneLook {
  half_width: 0.7,
  half_depth: 0.64,
  height: 0.9,
  lumpiness: 0.16,
  facets: 12,
  facet_reach: (0.62, 0.9),
  rounding: 0.03,
  bed: 0.6,
  ledge: 0.0,
  cracks: 5,
  grid: 98,
  crack_from: CRACKED_FROM,
};

/// Colours of the crust: the dark basalt with a rusty cast of `ember_rock_a` in
/// `renderer/models/props/index.js`.
const BASALT: StoneTones = StoneTones {
  rock: [0x3a, 0x2c, 0x28],
  moss: None,
  lichen: None,
};

/// Colour of the hot inside. Same value as the `glow` of `ember_rock_a` in index.js.
const GLOW: [u8; 3] = [0xff, 0x8a, 0x2e];

/// Height of the point the inside is drawn in toward, as a share of the rock's height:
/// the middle of the lump, which lies with 0.3 of its whole height underground.
const CORE_MIDDLE: f64 = 0.3;

/// The fewest squares round the lump at which its cracks are cut and its hot inside
/// shows through them: up close only. A crack cannot be cut narrower than a square, so
/// on the rung after it (69 squares round, against 98) it would be cut two fifths wider
/// and lie open over a floor too narrow for its squares to find.
const CRACKED_FROM: usize = 90;

/// The share of a crack's open floor that shows from outside: the walls of its V hide
/// the rest unless it is looked into square. Measured on the rock up close, where 7.6%
/// of what shows glows, seen from the south, the east and above (7.3–8.1% at twice the
/// stock quality, where the cracks are cut finer), against 15.5% of its skin that lies
/// over an open floor.
const FLOOR_SEEN: f64 = 0.46;

/// How many steps of glow the faces of the horizon's stand-in are painted in, above
/// none and up to [`MOST_GLOWING`]: no face is then more than a twenty-fourth of its
/// area off its own share, while each step is one part.
const GLOW_STEPS: usize = 6;

/// The most of a face of the horizon's stand-in that the bands cover: a face of it is
/// about as wide as a band is long between two crossings, so no more than half.
const MOST_GLOWING: f64 = 0.5;

/// How much one rock's size differs from another's, as a share either way.
const SIZE_SPREAD: f64 = 0.06;

/// Sets an ember rock's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 601;

/// An ember rock: a blocky lump of dark basalt whose cracks glow.
pub(super) fn ember_rock(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = SIZE.reference_height * dice.between(1.0 - SIZE_SPREAD, 1.0 + SIZE_SPREAD);
  let around = grid(CRUST.grid, detail);
  let mut again = dice.clone();
  let crust = stone(&StoneLook { height, ..CRUST }, around, &mut dice);

  if around >= CRACKED_FROM {
    paint_stone(&mut parts, &crust, &BASALT, &mut dice);

    // The inside is the same lump from the same draws, whole, on the same grid as the
    // crust, so the two skins differ only in the cracks.
    let middle = Vec3::new(0.0, height * CORE_MIDDLE, 0.0);
    // The inside is the same lump drawn in, so that it shows only along the floor of
    // each crack: as far as makes the crack lie open to it over the width a crack of
    // its true width does, however much wider the skin's squares make the crack. The
    // line where the two skins cross is the edge of the glow, so it is as fine as the
    // crack and not as coarse as the triangles.
    let core_share = 1.0 - open_depth(around);
    let core = stone(
      &StoneLook {
        height,
        cracks: 0,
        ..CRUST
      },
      around,
      &mut again,
    );

    parts.solid(
      core
        .shape
        .bent(|point| middle + (point - middle) * core_share),
      Paint::new(GLOW, Surface::Glow),
      Shading::Soft,
      false,
    );
  } else {
    // Farther off a crack is narrower than a face of the skin and cannot be cut. The
    // skin glows instead over the bands along the cracks' lines that lie within the
    // open width of a crack of its true width, narrowed to as much of it as the crack's
    // walls let show. The glow is then where the cracks are, as fine as they are and
    // in the amount they show, on any skin however coarse.
    let open = true_open_width();
    let (mut rock, mut glow) = (Shape::new(), Shape::new());
    // Each face of the skin, and the way out of the stone at each of its corners.
    // Where the skin repeats a point (along a seam), each copy is placed on the stone
    // by the first, so the faces either side of the seam part along the same lines.
    let bits = |point: Vec3| [point.x, point.y, point.z].map(f64::to_bits);
    let mut first_outward = BTreeMap::new();

    for (point, outward) in crust.shape.points.iter().zip(&crust.outward) {
      first_outward.entry(bits(*point)).or_insert(*outward);
    }

    let faces: Vec<([Vec3; 3], [Vec3; 3])> = crust
      .shape
      .triangles
      .iter()
      .filter_map(|triangle| {
        let point = |at: usize| crust.shape.points.get(place(triangle[at])).copied();
        let toward = |at: usize| {
          let point = crust.shape.points.get(place(triangle[at]))?;

          first_outward.get(&bits(*point)).copied()
        };
        let ((a, b), c) = point(0).zip(point(1)).zip(point(2))?;
        let ((wa, wb), wc) = toward(0).zip(toward(1)).zip(toward(2))?;

        Some(([a, b, c], [wa, wb, wc]))
      })
      .collect();

    // On the horizon's stand-in each face is painted instead with the mean of the
    // bands and the rock over it, in one of a few steps: its faces are as wide as the
    // whole crack pattern, and bands on them would be more triangles than it has.
    let horizon = detail.lod == Lod::Horizon;
    let mut steps = vec![Shape::new(); GLOW_STEPS + 1];

    for (corners, ways) in faces {
      let [oa, ob, oc] = ways.map(|way| crust.crack_offsets(way));
      let offsets: Vec<[f64; 3]> = oa
        .iter()
        .zip(&ob)
        .zip(&oc)
        .map(|((&a, &b), &c)| [a, b, c])
        .collect();

      if !horizon {
        part_face(corners, &offsets, open * FLOOR_SEEN, &mut rock, &mut glow);

        continue;
      }

      let (mut dark, mut lit) = (Shape::new(), Shape::new());

      part_face(corners, &offsets, open * FLOOR_SEEN, &mut dark, &mut lit);

      let (lit, dark) = (area(&lit), area(&dark));
      let share = lit / (lit + dark).max(f64::MIN_POSITIVE);
      let step = nearest(share * real(GLOW_STEPS) / MOST_GLOWING).min(GLOW_STEPS);
      let shape = if step == 0 {
        Some(&mut rock)
      } else {
        steps.get_mut(step)
      };

      if let Some(shape) = shape {
        let [a, b, c] = corners.map(|corner| shape.point(corner));

        shape.triangle(a, b, c);
      }
    }

    let [rock_color, glow_color] = [BASALT.rock, GLOW].map(srgb_to_linear);

    for (step, shape) in steps.into_iter().enumerate().skip(1) {
      let share = real(step) / real(GLOW_STEPS) * MOST_GLOWING;
      let mean = [0, 1, 2].map(|at| rock_color[at] + (glow_color[at] - rock_color[at]) * share);

      parts.solid(
        shape,
        Paint::linear(mean, Surface::Glow),
        Shading::Soft,
        false,
      );
    }

    parts.solid(
      rock,
      Paint::new(BASALT.rock, Surface::Stone)
        .shaded(UNDERSIDE)
        .mottled(MOTTLE),
      Shading::Soft,
      false,
    );
    parts.solid(glow, Paint::new(GLOW, Surface::Glow), Shading::Soft, false);
  }

  let mut model = parts.built(height);

  model
    .colliders
    .push(Collider::round(0.0, 0.0, GIRTH, height));
  model
}

/// The area of a shape's faces, in square metres.
fn area(shape: &Shape) -> f64 {
  shape
    .corners()
    .map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0)
    .sum()
}
