//! A picture being taken: for every pixel, what surface shows there.

use models::Vec3;

use crate::camera::Camera;
use crate::scan::scan;
use crate::scene::{Kind, Scene};

/// What one pixel shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Seen {
  /// Where the surface is, in metres.
  pub(crate) point: Vec3,
  /// Which way it faces: turned toward the camera for a sheet seen from behind, except
  /// a leaf, which keeps its own normal from both sides as the game lights it.
  pub(crate) normal: Vec3,
  /// Its own linear colour.
  pub(crate) color: [f64; 3],
  /// How it is lit.
  pub(crate) kind: Kind,
  /// True when a sheet is seen from its back: the sun then reaches the eye through it.
  pub(crate) from_behind: bool,
}

/// A picture before it is lit: depth and surface for every pixel.
pub(crate) struct Picture {
  /// The camera it was taken with.
  pub(crate) camera: Camera,
  /// Depth of what each pixel shows, in metres; infinite where nothing is.
  pub(crate) depth: Vec<f64>,
  /// What each pixel shows.
  pub(crate) seen: Vec<Option<Seen>>,
}

impl Picture {
  /// Takes the picture of `scene` with `camera`. The skin of a solid is drawn from
  /// outside only, as the game draws it; where the camera cuts the scene open at a
  /// height, the insides laid open are drawn as dark sections instead.
  pub(crate) fn taken(scene: &Scene, camera: Camera) -> Self {
    let pixels = camera.width * camera.height;
    let mut picture = Self {
      camera,
      depth: vec![f64::INFINITY; pixels],
      seen: vec![None; pixels],
    };

    for face in &scene.faces {
      let [a, b, c] = face.corners;
      let front = (b - a).cross(c - a).dot(camera.toward(a)) > 0.0;
      let kind = match (front || face.two_sided, camera.cut.is_finite()) {
        (true, _) => face.kind,
        (false, true) => Kind::Section,
        (false, false) => continue,
      };

      scan(&camera, face.corners, |at, depth, shares| {
        let blend = |corners: [Vec3; 3]| {
          corners[0] * shares[0] + corners[1] * shares[1] + corners[2] * shares[2]
        };
        let point = blend(face.corners);

        if point.y > camera.cut || depth >= picture.depth[at] {
          return;
        }

        let normal = blend(face.normals).unit_or(Vec3::Y);

        picture.depth[at] = depth;
        picture.seen[at] = Some(Seen {
          point,
          // The game lights a leaf by its own normal from both sides and turns any
          // other sheet's to the side looked at (`things.wgsl`).
          normal: if front || face.kind == Kind::Leaf {
            normal
          } else {
            -normal
          },
          color: [0, 1, 2].map(|channel| {
            face.colors[0][channel] * shares[0]
              + face.colors[1][channel] * shares[1]
              + face.colors[2][channel] * shares[2]
          }),
          kind,
          from_behind: !front,
        });
      });
    }

    picture
  }
}
