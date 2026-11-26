//! The forms the figure is built from.

/// The form of one part, with the sizes three.js is given for it, in meters. Each is
/// centred on its own origin with its long axis along y.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
  /// A cylinder with a half sphere at each end: `CapsuleGeometry`.
  Capsule {
    /// Radius of the cylinder and of the caps.
    radius: f64,
    /// Length of the cylinder alone; the caps add a radius at each end.
    middle: f64,
    /// Rings of faces in each cap.
    cap_segments: u32,
    /// Faces round the capsule.
    radial_segments: u32,
  },
  /// A cylinder or a cut-off cone with flat ends: `CylinderGeometry`.
  Cylinder {
    /// Radius at the top.
    top_radius: f64,
    /// Radius at the bottom.
    bottom_radius: f64,
    /// Height.
    height: f64,
    /// Faces round it.
    radial_segments: u32,
  },
  /// A sphere, or the cap of one from its top pole down: `SphereGeometry`.
  Sphere {
    /// Radius.
    radius: f64,
    /// Faces round it.
    width_segments: u32,
    /// Rings of faces from pole to pole (or to where the cap ends).
    height_segments: u32,
    /// How far down from the top pole the surface runs, in radians: pi is a whole sphere.
    polar_reach: f64,
  },
  /// A box: `BoxGeometry`.
  Cuboid {
    /// Size along x.
    width: f64,
    /// Size along y.
    height: f64,
    /// Size along z.
    depth: f64,
  },
  /// A cone with its point up and a flat base: `ConeGeometry`.
  Cone {
    /// Radius of the base.
    radius: f64,
    /// Height.
    height: f64,
    /// Faces round it.
    radial_segments: u32,
  },
}
