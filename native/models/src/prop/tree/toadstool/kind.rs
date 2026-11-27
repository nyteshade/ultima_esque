//! What one kind of toadstool is like.

/// One kind of gilled mushroom. Lengths are multiples of the cap's radius unless they
/// say otherwise, so one description serves every size in a clump.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Toadstool {
  /// Radius of the largest cap of a clump, in metres at scale 1.
  pub(super) cap_radius: f64,
  /// Height of the cap's dome above its rim when it is fully open.
  pub(super) dome: f64,
  /// Height of the boss at the middle of an open cap above the dome; 0 for none.
  pub(super) umbo: f64,
  /// Height of the cap's rim above the ground.
  pub(super) stem_height: f64,
  /// Radius of the stem.
  pub(super) stem_radius: f64,
  /// Radius of the bulb at the stem's foot.
  pub(super) bulb: f64,
  /// How far up the stem the ring left by the veil hangs, as a share of its height, and
  /// how far the ring stands out from the stem.
  pub(super) ring: (f64, f64),
  /// How many gills the cap has up close.
  pub(super) gills: usize,
  /// How many warts or scales the veil has left on the cap.
  pub(super) warts: usize,
  /// Radius of a wart or scale, and how high it stands as a share of that radius.
  pub(super) wart: (f64, f64),
  /// Colour of the cap, as sRGB bytes.
  pub(super) cap: [u8; 3],
  /// Colour of the warts or scales.
  pub(super) wart_color: [u8; 3],
  /// Colour of the stem, the ring and the gills.
  pub(super) pale: [u8; 3],
}
