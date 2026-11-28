//! A stretch of hedgerow as it is seen from beyond half a kilometre: a few rounded
//! masses standing for the many billows of the far level, so that the stand-in is lit
//! as the hedge it stands for is.

use super::billow::Billow;
use super::hedgerow_layout::summed_billows_up;

/// How far apart the billows the horizon level sums the hedge into stand, in metres:
/// three along a 10 m stretch, each standing for several of the far level's.
const HORIZON_SUMMED: f64 = 3.4;

/// How far a horizon billow reaches up from its middle, as a share of its top: flatter
/// than a far level's, so that the stand-in shows the hedge's outline and not a row of
/// bright domes.
const HORIZON_UP: f64 = 0.62;

/// How far a horizon billow reaches along the hedge, as a share of the spacing between
/// them: shorter than a far level's, so that three rounded masses read as a hedge and
/// not as one long loaf.
const HORIZON_LONG: f64 = 0.52;

/// The billows that stand for a stretch of hedgerow on the horizon: the far level's
/// billows summed into a few, each larger and flatter. A single ridge was tried and
/// could not be lit as the billows are: its few flat faces catch more sun than a crowd
/// of rounded ones with shade between them, and it stands too thin seen end on.
pub(super) fn horizon_billows(billows: &[Billow], depth: f64, crowned: bool) -> Vec<Billow> {
  // A stretch with a hawthorn or a tree in it gives the crown a billow of its own, so
  // the hedge itself is summed into fewer: the stand-in is given 64 triangles.
  let spacing = if crowned {
    HORIZON_SUMMED * 2.0
  } else {
    HORIZON_SUMMED
  };

  summed_billows_up(billows, depth, spacing, HORIZON_UP, HORIZON_LONG)
}
