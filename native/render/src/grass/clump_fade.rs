//! How ground cover thins and fades with distance from its focus.

use rules::grass::{RADIUS, grass_fade};

/// The clumps of a cell do not all shrink together as the cover fades: each has its own
/// stretch of the fade to shrink over, and the last of them is gone when the fade has
/// fallen to this share of whole. A clump's own stretch is what is left of 1.
///
/// At 0 every clump shrinks from first to last, as in the browser version, and every one
/// is drawn however small; at 1 each would vanish at a stroke. At three quarters a clump
/// shrinks over the last quarter of what the fade has left ([`clump_fade`]): over about
/// 7 m of ground for the first to go, where `rules::grass::grass_fade` begins, and over 2
/// to 3 m for the last before the rule's radius, which is half a second at a run of 5 m a
/// second and 60 m off, so nothing is seen to pop; and the clumps past their turn cost
/// nothing, because they are not sent to be drawn at all.
pub const THIN_SHARE: f64 = 0.75;

/// The share of a cell's clumps that go on standing beyond the rule's radius
/// (`rules::grass::RADIUS`), out to [`FAR_REACH_RADII`] of it: a quarter.
///
/// The browser version draws nothing beyond the radius, and from its camera's usual
/// place, 85 m behind and above the avatar, the grass is a dark disc on a bare field. A
/// quarter of the clumps, each drawn twice as wide ([`widening`]), cover the ground as
/// all of them did, so the field keeps its tone; their blades are then 15 to 22 cm wide,
/// which from 64 m and more, where alone they are that wide, is three pixels of a
/// picture 1080 high and still reads as grass. An eighth would want blades near three
/// times as wide, and clumps wider than the gaps between them.
pub const FAR_KEPT: f64 = 0.25;

/// How far the clumps that go on standing reach, in radii of the rule's
/// (`rules::grass::RADIUS`): to 256 m, of which the rule's own fade
/// (`rules::grass::FADE_FROM`) leaves the first 141 m whole.
///
/// The camera's usual place behind the avatar (a view 11 tiles wide, 32 degrees down)
/// sees the ground out to about 200 m beyond the avatar at the top of the picture. Four
/// radii reach past that, and what lies beyond them is seen at so flat an angle, or from
/// so far, that the last of the fade is lost in it.
pub const FAR_REACH_RADII: f64 = 4.0;

/// How much of itself the ground cover shows `distance` meters from its focus, 0–1: whole
/// out to where the rule's fade begins, down to [`FAR_KEPT`] of its clumps at the rule's
/// radius, and that share fading by the same rule at [`FAR_REACH_RADII`] times the
/// radius. [`kept_share`] of this is the share of the clumps that stand.
#[must_use]
pub fn cover_fade(distance: f64) -> f64 {
  let far = FAR_KEPT * THIN_SHARE;

  far * grass_fade(RADIUS * FAR_REACH_RADII, distance) + (1.0 - far) * grass_fade(RADIUS, distance)
}

/// How much of itself one clump shows, 0–1, where the cover as a whole shows `fade` of
/// itself ([`cover_fade`], 1 for whole). `rank` is the clump's turn among the clumps of
/// its kind in its cell, from 0 for the last to go up to, but not reaching, 1 for the
/// first.
///
/// Every clump is whole at a fade of 1 and gone at 0; in between the field thins, the
/// clumps still standing nearer their full height, instead of the whole field shrinking
/// to stubble. A clump's stretch is the last `1 - THIN_SHARE` of the fade there is left,
/// so that where a quarter of the clumps stand on, most of that quarter stand whole; but
/// never less than that share of the far field's own fade, or the very last clumps, with
/// no fade left to shrink over, would vanish at a stroke at the far reach.
#[must_use]
pub fn clump_fade(fade: f64, rank: f64) -> f64 {
  let stretch = (1.0 - THIN_SHARE) * fade.max(FAR_KEPT * THIN_SHARE);

  ((fade - rank * THIN_SHARE) / stretch).clamp(0.0, 1.0)
}

/// The share of a cell's clumps that show anything at all where the cover shows `fade` of
/// itself: those whose rank is below it. [`clump_fade`] is 0 for the rest.
#[must_use]
pub fn kept_share(fade: f64) -> f64 {
  (fade / THIN_SHARE).clamp(0.0, 1.0)
}

/// How many times as wide a clump is drawn, level with the ground, where the cover shows
/// `fade` of itself: as much wider as keeps the ground the standing clumps cover the
/// same while their number falls to [`FAR_KEPT`] of the whole, which is 1 over the square
/// root of the share kept. Fewer than that are not widened further: there the cover is
/// meant to fade.
#[must_use]
pub fn widening(fade: f64) -> f64 {
  1.0 / kept_share(fade).clamp(FAR_KEPT, 1.0).sqrt()
}
