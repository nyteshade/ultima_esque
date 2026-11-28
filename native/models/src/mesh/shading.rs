//! How a shape's faces meet at their edges when it is lit.

/// How sharply the faces of a shape meet: which neighbours a corner's normal is averaged
/// over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shading {
  /// Every face is flat and every edge shows: sawn timber, cut stone.
  Flat,
  /// Faces within [`SOFT_CREASE_DEGREES`] of each other blend; sharper edges show. A
  /// cylinder gets a round side and crisp ends.
  Soft,
  /// Faces within [`ROUND_CREASE_DEGREES`] of each other blend: a weathered rock, a
  /// crown of leaves. The browser version's `roundOff`.
  Round,
  /// Faces within [`FACE_CREASE_DEGREES`] of each other blend, and anything sharper
  /// shows: a face, where the flanks of the nose and the wings of the nostrils must not
  /// soften into the cheek.
  Faced,
}

/// The widest angle between two faces that still blends under [`Shading::Soft`], in
/// degrees. A twelve-sided column turns 30° at each edge and must read as round; a box's
/// 90° must stay sharp. Forty leaves room on both sides.
const SOFT_CREASE_DEGREES: f64 = 40.0;

/// The widest angle that blends under [`Shading::Round`], in degrees. Under 90, so a
/// corner's normal never ends up square to (or behind) one of the faces it lights.
const ROUND_CREASE_DEGREES: f64 = 80.0;

/// The widest angle that blends under [`Shading::Faced`], in degrees: over the forty a
/// sawn edge keeps and under the eighty of weathered stone, which holds the crease of a
/// nostril and the flank of a nose while leaving the cheek round.
const FACE_CREASE_DEGREES: f64 = 55.0;

impl Shading {
  /// The cosine of the widest angle between two faces that still blend. Above 1 for
  /// [`Shading::Flat`], which no pair of faces reaches.
  pub(crate) fn blend_cosine(self) -> f64 {
    match self {
      Self::Flat => f64::INFINITY,
      Self::Soft => SOFT_CREASE_DEGREES.to_radians().cos(),
      Self::Round => ROUND_CREASE_DEGREES.to_radians().cos(),
      Self::Faced => FACE_CREASE_DEGREES.to_radians().cos(),
    }
  }
}
