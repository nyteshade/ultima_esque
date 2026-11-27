//! How a conifer's needles are drawn at one rung of detail.

use crate::detail::Detail;

use super::bough::Needles;
use super::kind::Conifer;

/// How many times coarser than near (at quality 1) a rung may be and still draw every
/// twig as a card: four, the middle level, from 30 m, where a twig of 16 cm is still
/// three pixels long. Past it each branchlet is drawn as two sprays, at first every
/// one of them, so that the cards halve from one rung to the next.
const TWIGS_UNTIL: f64 = 4.0;

/// The least a rung's branchlets are thinned to, as a share of their stock spacing: a
/// half, so that no quality asks for more than twice the sprays of the middle level.
const LEAST_THINNING: f64 = 0.5;

/// How the needles of `kind` are drawn at `detail`, and the kind as they are drawn: to
/// the middle level every twig a card, its twigs and branchlets thinned each by the
/// root of how coarse the rung is, and each card grown by as much as both: a little in
/// length (the root of the thinning), as it stands for the twigs beyond it along the
/// branchlet as well, and the rest in width, for those beside it, so that a twig
/// reaches little farther than it grew; from 60 m out every drawn
/// branchlet two cards, each rung with half the branchlets of the one before and each
/// card with the area of those it stands for. Every rung has about half the cards of
/// the one before, and the same needles in them.
pub(super) fn needling(kind: &Conifer, detail: Detail) -> (Needles, Conifer) {
  let coarser = detail.coarsening() / detail.quality;

  if coarser <= TWIGS_UNTIL {
    let thin = coarser.sqrt();

    return (
      Needles::Twigs,
      Conifer {
        branchlet_spacing: kind.branchlet_spacing * thin,
        twig_spacing: kind.twig_spacing * thin,
        twig: kind.twig * thin.sqrt(),
        needle: kind.needle * thin * thin.sqrt(),
        ..*kind
      },
    );
  }

  (
    Needles::Sprays {
      thin: (coarser / (2.0 * TWIGS_UNTIL)).max(LEAST_THINNING),
    },
    *kind,
  )
}
