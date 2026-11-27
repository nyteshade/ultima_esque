//! The fences and hedges that close a plot.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::building::{BuildingKind, BuildingStyle, Footprint};
use crate::yard::{HedgeGrowth, YardItem};

use super::facing::Facing;
use super::lot::Lot;
use super::site::SiteThing;
use super::site_builder::SiteBuilder;

/// The room a yard fence is given, in metres: the thickest there is, the post-and-rail
/// fence's 0.14 m post (`POST` in `yard/fence.rs`); a paling's post is 0.1 m and a
/// hurdle's stake less.
pub(super) const FENCE: f64 = 0.14;

/// What a settlement fences its plots with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fencing {
  /// Riven posts and rails: a paddock's fence, and a castle's.
  Rails,
  /// Pointed pales nailed to rails: a town garden's, which keeps hens in and dogs
  /// out.
  Pales,
  /// Woven wattle hurdles: a village croft's, made of what the hedge gives.
  Hurdles,
}

impl Fencing {
  /// A fence of this kind, `length` metres long.
  fn item(self, length: f64) -> YardItem {
    match self {
      Self::Rails => YardItem::Fence { length },
      Self::Pales => YardItem::Paling { length },
      Self::Hurdles => YardItem::Hurdle { length },
    }
  }
}

/// Thickness of a clipped hedge round a garden or a churchyard, in metres, with the
/// twigs that stand out of it: a yard of hedge and a hand each side.
pub(super) const HEDGE: f64 = 1.2;

/// How much of a hedge's thickness is the hedge itself, in metres: the rest of
/// [`HEDGE`] is the twigs its model sets outside its own measure.
const HEDGE_BODY: f64 = 1.0;

/// How far off its wall a hanging sign's bracket is fixed, in metres: its back plate
/// is a centimetre thick behind its own origin, and a centimetre of bolt.
const SIGN_OFF: f64 = 0.02;

/// The shortest stretch of fence or hedge worth setting, in metres: a post and a rail.
const LEAST: f64 = 0.6;

impl SiteBuilder {
  /// Sets a fence running back through a lot at `along`, from `from` to `to` metres
  /// back.
  pub(super) fn fence_back(&mut self, lot: &Lot, along: f64, from: f64, to: f64) {
    if to - from >= LEAST {
      let (x, z) = lot.at(along, f64::midpoint(from, to));

      let fence = self.fencing.item(to - from);

      self.yard(fence, x, z, lot.turn() + FRAC_PI_2);
    }
  }

  /// Sets a fence running along a lot at `back`, from `from` to `to` metres along.
  pub(super) fn fence_along(&mut self, lot: &Lot, back: f64, from: f64, to: f64) {
    if to - from >= LEAST {
      let (x, z) = lot.at(f64::midpoint(from, to), back);

      // A paling shows its pales to whoever is outside the plot: behind it.
      let fence = self.fencing.item(to - from);

      self.yard(fence, x, z, lot.turn() + PI);
    }
  }

  /// Sets a hedge running back through a lot, its middle at `along`, from `from` to
  /// `to` metres back; a fence where `hedged` is false (dry country grows no hedges).
  pub(super) fn hedge_back(&mut self, lot: &Lot, hedged: bool, along: f64, from: f64, to: f64) {
    if !hedged {
      self.fence_back(lot, along, from, to);
    } else if to - from >= HEDGE {
      let (x, z) = lot.at(along, f64::midpoint(from, to));

      self.yard(
        YardItem::Hedge {
          width: to - from - (HEDGE - HEDGE_BODY),
          depth: HEDGE_BODY,
          growth: HedgeGrowth::Clipped,
        },
        x,
        z,
        lot.turn() + FRAC_PI_2,
      );
    }
  }

  /// Sets a hedge running along a lot, its middle at `back`, from `from` to `to`
  /// metres along; a fence where `hedged` is false.
  pub(super) fn hedge_along(&mut self, lot: &Lot, hedged: bool, back: f64, from: f64, to: f64) {
    if !hedged {
      self.fence_along(lot, back, from, to);
    } else if to - from >= HEDGE {
      let (x, z) = lot.at(f64::midpoint(from, to), back);

      self.yard(
        YardItem::Hedge {
          width: to - from - (HEDGE - HEDGE_BODY),
          depth: HEDGE_BODY,
          growth: HedgeGrowth::Clipped,
        },
        x,
        z,
        lot.turn(),
      );
    }
  }

  /// Hangs a painted sign on a wall that stands on a lot's front line (or `back`
  /// metres behind it), `along` metres along, standing out over the street.
  pub(super) fn sign(&mut self, lot: &Lot, along: f64, back: f64, colours: ([u8; 3], [u8; 3])) {
    // Its back plate's bolts stand it a finger off the wall.
    let (x, z) = lot.at(along, back - SIGN_OFF);

    self.yard(
      YardItem::HangingSign {
        board: colours.0,
        emblem: colours.1,
      },
      x,
      z,
      lot.turn(),
    );
  }

  /// Stands a building of `kind` in a lot with one side wall at `from` metres along
  /// and its own front `back` metres behind the lot's, facing `facing` (which may be
  /// another way than the lot's). Returns where its far side wall is along the lot and
  /// how far back its far wall is, or `None` if there was no room.
  pub(super) fn building_in(
    &mut self,
    lot: &Lot,
    kind: BuildingKind,
    style: &BuildingStyle,
    facing: Facing,
    from: f64,
    back: f64,
  ) -> Option<(f64, f64)> {
    let SiteThing::Building(plan) = self.plan(kind, style) else {
      return None;
    };
    let Footprint::Rect { width, depth } = plan.footprint else {
      return None;
    };
    // A building turned across the lot lies with its depth along the lot's front.
    let (across, deep) = if facing == lot.facing || facing == lot.facing.back() {
      (width, depth)
    } else {
      (depth, width)
    };
    let (x, z) = lot.at(from + across / 2.0, back + deep / 2.0);

    self
      .stand(SiteThing::Building(plan), x, z, facing.turn())
      .then_some((from + across, back + deep))
  }
}
