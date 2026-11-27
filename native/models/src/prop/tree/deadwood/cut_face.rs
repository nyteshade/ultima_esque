//! The cut end of a log or the top of a stump: its growth rings, and the shape the saw
//! and the falling tree left it.

use std::f64::consts::TAU;

use rules::color::{Rgb, lerp, srgb_to_linear};

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Surface, Vertex};
use crate::number::{index, narrow, real};
use crate::prop::tree::palette::{CUT_WOOD, HOLLOW_WOOD, RING_WOOD};
use crate::prop::tree::timber::full_width;
use crate::shape::scatter;

/// Sides of a cut face up close.
const FACE_SIDES: usize = 48;

/// Growth rings drawn on a cut face up close. A trunk half a metre through that grew
/// 4 mm a year has sixty; each drawn ring stands for about four of them, which is as
/// fine as rings can be told on a weathered end from a pace away.
const RINGS: usize = 16;

/// The share of a year's ring that is the pale wood of spring; the rest is the dense,
/// dark wood of late summer.
const SPRING_SHARE: f64 = 0.7;

/// The share of the face's radius that is heartwood, and how far toward the dark of
/// the rings its colour is moved: the heart of an oak or a pine is darker than its
/// sapwood.
const HEARTWOOD: (f64, f64) = (0.6, 0.3);

/// How far behind the face the wood it is set into goes, in metres, beyond the face's
/// own deepest point: the plug that makes the face a closed solid inside its bark.
const SET_IN: f64 = 0.06;

/// How deep a hollow goes, as a multiple of the face's radius: out of sight.
const HOLLOW_DEPTH: f64 = 1.2;

/// Seed of the torn fibres of a hinge. Any fixed number serves.
const TEAR_SEED: u32 = 0x7465_6172;

/// One cut face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct CutFace {
  /// The middle of the face.
  pub(super) center: Vec3,
  /// The way the face looks, one metre long.
  pub(super) facing: Vec3,
  /// A direction in the face's plane, one metre long: the way the tree fell.
  pub(super) across: Vec3,
  /// Radius of the face, in metres: the wood inside the bark.
  pub(super) radius: f64,
  /// The share of the radius, from the middle, that has rotted hollow; 0 for sound
  /// wood.
  pub(super) hollow: f64,
  /// Colour of the plug's side, where it shows between the face and the bark.
  pub(super) rim: [u8; 3],
}

/// How a felled tree's stump and butt are shaped, as shares of the cut's radius and
/// metres: the tree is felled by sawing a notch a third of the way through on the side
/// it is to fall to, then a back cut from the other side a little above the notch's
/// floor, leaving a strip of holding wood (the hinge) that tears as the tree goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Felling {
  /// Where the hinge is across the face, in radii from its middle toward the fall: a
  /// notch a third of the diameter deep puts it a third of a radius out.
  pub(super) hinge_at: f64,
  /// Half the hinge's width, in radii: the holding wood is a tenth of the diameter.
  pub(super) hinge_half: f64,
  /// How high the hinge's torn fibres stand, in metres.
  pub(super) tear: f64,
  /// How far the notch's floor is below the back cut at the hinge, in metres.
  pub(super) step: f64,
  /// How steeply the notch's face falls away from the hinge, as metres down for each
  /// metre across: 0 for a stump (the notch's floor is level), 1 for the butt of the
  /// log (the notch's upper face went with the tree, cut at 45 degrees).
  pub(super) slope: f64,
}

impl Felling {
  /// How far the cut stands above (or, negative, below) the back cut's plane at the
  /// point `across` radii toward the fall and `along` radii along the hinge, on a face
  /// of `radius` metres.
  pub(super) fn stands(&self, across: f64, along: f64, radius: f64) -> f64 {
    let from_hinge = across - self.hinge_at;

    if from_hinge.abs() <= self.hinge_half {
      // Torn fibres: each a different height.
      let fibre = scatter(Vec3::new((along * FIBRES).floor(), 0.0, 0.0), TEAR_SEED);

      self.tear * (0.3 + 0.7 * (fibre + 1.0) / 2.0)
    } else if from_hinge > 0.0 {
      -self.step - self.slope * (from_hinge - self.hinge_half) * radius
    } else {
      0.0
    }
  }
}

/// How many fibres of a hinge are told apart across one radius of the face.
const FIBRES: f64 = 14.0;

/// Adds a cut face to `mesh` as a closed plug: the face itself, standing off its plane
/// by `stands` metres at each point (given the point's place in radii toward `across`
/// and square to it), its rings painted band by band, and a side and a back that close
/// it inside the bark.
pub(super) fn add_cut_face(
  mesh: &mut Mesh,
  face: &CutFace,
  detail: Detail,
  stands: impl Fn(f64, f64) -> f64,
) {
  let sides = detail.sides(FACE_SIDES);
  // (A face of few sides has its corners stood out, as the bark round it has.)
  let radius = face.radius * full_width(sides);
  let rings = detail.bands(RINGS);
  let other = face.facing.cross(face.across);
  let (pale, dark) = (srgb_to_linear(CUT_WOOD), srgb_to_linear(RING_WOOD));
  let hollow = srgb_to_linear(HOLLOW_WOOD);
  let around = |side: usize| {
    let angle = TAU * real(side % sides) / real(sides);

    (angle.cos(), angle.sin())
  };
  let place = |share: f64, side: usize| {
    let (u, v) = around(side);
    let sunk = if share < face.hollow {
      -radius * HOLLOW_DEPTH
    } else {
      0.0
    };

    face.center
      + (face.across * u + other * v) * (share * radius)
      + face.facing * (stands(u * share, v * share) + sunk)
  };
  let mut corner = |at: Vec3, normal: Vec3, color: Rgb| {
    mesh.vertices.push(Vertex {
      position: [narrow(at.x), narrow(at.y), narrow(at.z)],
      normal: [narrow(normal.x), narrow(normal.y), narrow(normal.z)],
      color: color.map(narrow),
      surface: Surface::Wood,
      wind: 0.0,
      // The fibres of cut wood run square to the cut: its grain is end grain.
      along: [
        narrow(face.facing.x),
        narrow(face.facing.y),
        narrow(face.facing.z),
      ],
    });

    index(mesh.vertices.len() - 1)
  };
  let mut triangles: Vec<[u32; 3]> = Vec::new();
  // Each ring is a band of spring wood and a band of summer wood, each with corners of
  // its own so that its colour ends where it does.
  let mut bands: Vec<(f64, f64, bool)> = Vec::new();

  for ring in 0..rings {
    let (from, to) = (real(ring) / real(rings), real(ring + 1) / real(rings));
    let turn = from + (to - from) * SPRING_SHARE;

    bands.push((from, turn, false));
    bands.push((turn, to, true));
  }

  for (from, to, summer) in bands {
    let heart = if to <= HEARTWOOD.0 { HEARTWOOD.1 } else { 0.0 };
    let color = if to <= face.hollow {
      hollow
    } else if summer {
      dark
    } else {
      lerp(pale, dark, heart)
    };

    for side in 0..sides {
      let inner = [
        corner(place(from, side), face.facing, color),
        corner(place(from, side + 1), face.facing, color),
      ];
      let outer = [
        corner(place(to, side), face.facing, color),
        corner(place(to, side + 1), face.facing, color),
      ];

      triangles.push([inner[0], outer[0], outer[1]]);

      // The innermost band meets at the middle, where its inner edge has no length.
      if from > 0.0 {
        triangles.push([inner[0], outer[1], inner[1]]);
      }
    }
  }

  // The plug's side, from the face's edge back into the wood, and its back.
  let deepest = (0..sides)
    .map(|side| (place(1.0, side) - face.center).dot(face.facing))
    .fold(0.0, f64::min);
  let back = |side: usize| {
    let (u, v) = around(side);

    face.center + (face.across * u + other * v) * radius + face.facing * (deepest - SET_IN)
  };
  let rim = srgb_to_linear(face.rim);
  let middle = corner(
    face.center + face.facing * (deepest - SET_IN),
    -face.facing,
    rim,
  );

  for side in 0..sides {
    let out = |side: usize| {
      let (u, v) = around(side);

      face.across * u + other * v
    };
    let edge = [
      corner(place(1.0, side), out(side), rim),
      corner(place(1.0, side + 1), out(side + 1), rim),
    ];
    let behind = [
      corner(back(side), out(side), rim),
      corner(back(side + 1), out(side + 1), rim),
    ];
    let under = [
      corner(back(side), -face.facing, rim),
      corner(back(side + 1), -face.facing, rim),
    ];

    triangles.push([edge[0], behind[0], behind[1]]);
    triangles.push([edge[0], behind[1], edge[1]]);
    triangles.push([middle, under[1], under[0]]);
  }

  mesh.indices.extend(triangles.into_iter().flatten());
}
