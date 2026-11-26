//! How a clump goes when its blades are too narrow on screen to show.

use world::noise::smoothstep;

/// A clump is gone where its blades are narrower than this on screen, in pixels, and
/// whole from [`WHOLE_FROM_BLADE_PIXELS`].
///
/// The picture is drawn with four samples a pixel (`HdrTarget::SAMPLES`), which lie about
/// half a pixel apart. A blade half a pixel wide still lands on a sample in most pixels it
/// crosses and reads as the grain of a field; one a quarter of a pixel wide misses more
/// samples than it hits, and what it hits flickers as the camera moves. So grass seen from
/// high above goes, between the two, and its triangles with it.
pub const GONE_BELOW_BLADE_PIXELS: f64 = 0.25;

/// See [`GONE_BELOW_BLADE_PIXELS`].
pub const WHOLE_FROM_BLADE_PIXELS: f64 = 0.5;

/// How wide something `width_meters` wide is on screen, in pixels, `distance_meters` from
/// the eye, in a picture `picture_height_pixels` high whose view spans up and down an
/// angle whose half has the tangent `half_height_tangent` (`Camera::half_extents`).
#[must_use]
pub fn blade_pixels(
  width_meters: f64,
  distance_meters: f64,
  picture_height_pixels: f64,
  half_height_tangent: f64,
) -> f64 {
  width_meters * picture_height_pixels / (2.0 * half_height_tangent * distance_meters)
}

/// How much of itself a clump shows, 0–1, whose blades are `pixels` wide on screen.
#[must_use]
pub fn seen_share(pixels: f64) -> f64 {
  smoothstep(GONE_BELOW_BLADE_PIXELS, WHOLE_FROM_BLADE_PIXELS, pixels)
}
